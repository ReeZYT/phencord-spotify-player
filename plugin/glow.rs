//! The colors of a cover, blurred and dark, for behind the song in the big player.
//! Discord can't blur anything itself, so this is a picture too.

/// So few colors that nobody can see what is on the cover.
pub(super) const COLORS: u32 = 5;
pub(super) const SIDE: u32 = 128;
/// Gray text needs a dark ground: a contrast of at least 4.5, that's what the WCAG
/// asks for (level AA). This is how bright that ground can be, white is 1.
const BRIGHTEST: f32 = 0.026;
/// Screens show half of a number much darker than half as bright.
const GAMMA: f32 = 2.2;
const OPACITY: f32 = 0.9;

/// `colors` is the cover with [`COLORS`] pixels per side. The result gets more
/// and more transparent towards the bottom.
pub(super) fn draw(colors: &[u8]) -> Vec<u8> {
   let mut out = Vec::with_capacity((SIDE * SIDE * 4) as usize);
   for y in 0..SIDE {
      let alpha = OPACITY * (1.0 - smooth(y as f32 / (SIDE - 1) as f32));
      for x in 0..SIDE {
         let color = color_at(colors, x, y);
         let dark = (BRIGHTEST / brightness(color).max(BRIGHTEST)).powf(1.0 / GAMMA);
         out.extend(color.map(|part| (part * dark) as u8));
         out.push((alpha * 255.0) as u8);
      }
   }
   out
}

/// How bright a color looks, from 0 to 1.
fn brightness([r, g, b]: [f32; 3]) -> f32 {
   let light = |part: f32| (part / 255.0).powf(GAMMA);
   0.2126 * light(r) + 0.7152 * light(g) + 0.0722 * light(b)
}

/// Slow at both ends.
fn smooth(part: f32) -> f32 {
   part * part * (3.0 - 2.0 * part)
}

/// Between the four closest colors.
fn color_at(colors: &[u8], x: u32, y: u32) -> [f32; 3] {
   let last = COLORS - 1;
   let split = |pixel: u32| {
      let place = pixel as f32 / (SIDE - 1) as f32 * last as f32;
      let first = (place as u32).min(last - 1);
      (first, smooth(place - first as f32))
   };
   let ((left, right_share), (top, bottom_share)) = (split(x), split(y));
   std::array::from_fn(|part| {
      let color = |x, y| f32::from(colors[((y * COLORS + x) * 4) as usize + part]);
      let mix = |a: f32, b: f32, share: f32| a + (b - a) * share;
      let row = |y| mix(color(left, y), color(left + 1, y), right_share);
      mix(row(top), row(top + 1), bottom_share)
   })
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn gray_text_stays_readable() {
      // Discord's color for less important text in the dark theme.
      const GRAY: [u8; 3] = [148, 155, 164];
      let bright = [255, 240, 200, 255].repeat((COLORS * COLORS) as usize);
      let glow = draw(&bright);
      let linear = |part: u8| {
         let part = f32::from(part) / 255.0;
         if part <= 0.04 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
      };
      let light = |[r, g, b]: [u8; 3]| 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
      let pixels = glow.as_chunks::<4>().0;
      for &[r, g, b, _] in pixels {
         assert!((light(GRAY) + 0.05) / (light([r, g, b]) + 0.05) >= 4.5);
      }
      assert!(pixels[0][3] > 200 && pixels[pixels.len() - 1][3] == 0, "it should fade out");
   }
}
