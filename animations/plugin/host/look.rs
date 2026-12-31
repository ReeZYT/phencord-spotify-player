//! Moves and fades elements of Discord. `hook.sh` adds this as a submodule of Phencord's
//! `ui_tap::node`, so it can use the private parts of [`UiNode`].

use super::{
   super::theme_rules::style_spans_fit,
   UiNode,
};

/// Discord's `Option<Length>`: what kind of length it is, then the number.
const SIDE_SIZE: usize = 8;
const PIXELS: u32 = 0;
/// Larger ones are `None` and `auto`.
const LAST_KIND: u32 = 2;
/// Which side of an element is which, in the order of Discord.
const TOP: usize = 0;
const RIGHT: usize = 1;
const BOTTOM: usize = 2;
const LEFT: usize = 3;
/// `Some` of an `Option<f32>`.
const SOME: u32 = 1;

impl UiNode<'_> {
   /// Draws the element and everything in it `shift` pixels further right and down, and
   /// only as visible as `opacity`. Nothing around it moves. Returns whether that's
   /// possible.
   pub(crate) fn set_look(&mut self, shift: [f32; 2], opacity: f32) -> bool {
      let Some(offsets) = self.syms.style_offsets else {
         return false;
      };
      let size = self.syms.style_alloc_size.map_or(offsets.bytes, |size| size.min(offsets.bytes));
      if !style_spans_fit(&offsets, size) {
         return false;
      }
      // SAFETY: `inter` is live while the node exists, and Phencord has found the style of
      // this version of Discord there.
      let style = unsafe { self.inter.add(self.syms.style_off).cast::<*mut u8>().read_unaligned() };
      if style.is_null() {
         return false;
      }
      // SAFETY: both places are inside of the style, see `style_spans_fit`. Discord builds
      // a new one for every frame, and nobody else uses it before we return.
      unsafe {
         fade(style.add(offsets.opacity), opacity);
         let inset = style.add(offsets.inset);
         push(inset, [LEFT, RIGHT], shift[0]);
         push(inset, [TOP, BOTTOM], shift[1]);
      }
      true
   }

   /// The name of the nearest element around this one that has a name.
   pub(crate) fn id_around(&self) -> Option<&str> {
      self.nearest_id()
   }
}

/// # Safety
/// `at` must be the `Option<f32>` of the opacity.
unsafe fn fade(at: *mut u8, opacity: f32) {
   if opacity >= 1.0 {
      return;
   }
   // SAFETY: that's what the caller promises.
   unsafe {
      let (kind, value) = (at.cast::<u32>(), at.add(4).cast::<f32>());
      let before = if kind.read_unaligned() == SOME { value.read_unaligned() } else { 1.0 };
      kind.write_unaligned(SOME);
      value.write_unaligned(before * opacity);
   }
}

/// Moves an element away from the first of two `sides`. If Discord only says how far it is
/// from the second one, it has to come closer to that.
///
/// # Safety
/// `inset` must be the four sides of an element.
unsafe fn push(inset: *mut u8, sides: [usize; 2], by: f32) {
   if by == 0.0 {
      return;
   }
   // SAFETY: that's what the caller promises.
   unsafe {
      let side = |side: usize| {
         let kind = inset.add(side * SIDE_SIZE).cast::<u32>();
         (kind, kind.add(1).cast::<f32>())
      };
      let is_set = |index: usize| side(sides[index]).0.read_unaligned() <= LAST_KIND;
      let (index, by) = if !is_set(0) && is_set(1) { (1, -by) } else { (0, by) };
      let (kind, value) = side(sides[index]);
      let before = match kind.read_unaligned() {
         PIXELS => value.read_unaligned(),
         other if other > LAST_KIND => 0.0,
         // Relative to the window or the font, it just fades then.
         _ => return,
      };
      kind.write_unaligned(PIXELS);
      value.write_unaligned(before + by);
   }
}

#[cfg(test)]
mod tests {
   use super::{
      BOTTOM,
      LEFT,
      RIGHT,
      TOP,
      fade,
      push,
   };

   const NONE: (u32, f32) = (0xFFFF_FFFE, 0.0);
   const AUTO: (u32, f32) = (u32::MAX, 0.0);

   type Sides = [(u32, f32); 4];

   fn pushed(sides: Sides, x: f32, y: f32) -> Sides {
      let mut bytes: Vec<u8> = sides
         .iter()
         .flat_map(|(kind, value)| [kind.to_ne_bytes(), value.to_ne_bytes()])
         .flatten()
         .collect();
      // SAFETY: that's the layout of the four sides.
      unsafe {
         push(bytes.as_mut_ptr(), [LEFT, RIGHT], x);
         push(bytes.as_mut_ptr(), [TOP, BOTTOM], y);
      }
      std::array::from_fn(|side| {
         let word = |at: usize| bytes[side * 8 + at..][..4].try_into().unwrap();
         (u32::from_ne_bytes(word(0)), f32::from_ne_bytes(word(4)))
      })
   }

   fn faded(kind: u32, value: f32, opacity: f32) -> (u32, f32) {
      let mut words = [kind, value.to_bits()];
      // SAFETY: that's the layout of the opacity.
      unsafe { fade(words.as_mut_ptr().cast(), opacity) };
      (words[0], f32::from_bits(words[1]))
   }

   #[test]
   fn moves_what_has_no_place_yet() {
      assert_eq!(pushed([NONE; 4], 5.0, 7.0), [(0, 7.0), NONE, NONE, (0, 5.0)]);
      assert_eq!(pushed([AUTO; 4], 0.0, 7.0), [(0, 7.0), AUTO, AUTO, AUTO]);
   }

   #[test]
   fn keeps_the_place_that_something_has() {
      let sides = [(0, 10.0), NONE, NONE, (0, 20.0)];
      assert_eq!(pushed(sides, 5.0, 7.0), [(0, 17.0), NONE, NONE, (0, 25.0)]);
      let sides = [NONE, (0, 10.0), (0, 20.0), NONE];
      assert_eq!(pushed(sides, 4.0, 5.0), [NONE, (0, 6.0), (0, 15.0), NONE], "from the other side");
      let sides = [(2, 0.5), NONE, NONE, (1, 2.0)];
      assert_eq!(pushed(sides, 4.0, 5.0), sides, "those aren't pixels");
   }

   #[test]
   fn fades_on_top_of_what_discord_does() {
      assert_eq!(faded(0, 0.0, 0.5), (1, 0.5));
      assert_eq!(faded(1, 0.5, 0.5), (1, 0.25));
      assert_eq!(faded(0, 0.0, 1.0), (0, 0.0));
   }
}
