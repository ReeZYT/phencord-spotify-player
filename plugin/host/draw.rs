//! Turns [`Part`]s into Discord's UI elements. `hook.sh` adds this as a submodule
//! of Phencord's `gpui::ui_kit`, so it can use the private helpers in there.

mod shape;

use phencord_themes::{
   ElementStyle,
   FlexDir,
   LengthVal,
};

use super::icon_id;
use crate::gpui::{
   builder::Builder,
   raw_div::{
      RawDiv,
      RawImg,
   },
   style::{
      ALIGN_CENTER,
      CURSOR_POINTER,
      JUSTIFY_CENTER,
      OVERFLOW_HIDDEN,
      OVERFLOW_SCROLL,
      POSITION_ABSOLUTE,
      POSITION_RELATIVE,
      StyleMut,
      encode_length,
      gpui_px,
   },
};
use crate::{
   plugins::{
      api::{
         MouseButton,
         Ui,
         UiColor,
      },
      spotify_player::{
         glyphs,
         parts::{
            Glyph,
            GlyphButton,
            Layer,
            Panel,
            Part,
         },
      },
   },
   theme_hook::hsla_to_rgba_u32,
};

/// Pixels per rem, lengths in rem scale with Discord's zoom.
const REM: f32 = 16.0;
/// Size of the icon relative to the button, same as Discord's.
const ICON_SCALE: f32 = 0.5625;
const TRANSPARENT: u32 = 0x0000_0000;

/// Discord only remembers the position of elements that it knows by name.
fn scrolls(ui: &Ui) -> bool {
   matches!(ui, Ui::SpotifyPart(part) if matches!(&**part, Part::Panel(panel) if panel.scroll.is_some()))
}

impl Builder {
   pub(super) fn ui_part(&self, part: &Part, plugin: usize) -> Option<RawDiv> {
      match part {
         Part::Panel(panel) => Some(self.ui_panel(panel, plugin)),
         Part::File {
            id,
            path,
            size,
            radius,
         } => {
            let (size, radius) = (LengthVal::Rem(size / REM), LengthVal::Rem(radius / REM));
            self.ui_file(id, path, size, radius)
         },
         // Its dark colors would only look dirty in a light theme.
         Part::Glow { path, size } if self.pal.modal_bg[2] < 0.5 => {
            self.ui_file("phencord-player-glow", path, LengthVal::Rem(size / REM), LengthVal::DevicePx(0.0))
         },
         Part::Glow { .. } => None,
         Part::GlyphButton(button) => self.ui_glyph_button(button, plugin),
         Part::Shape { shape, color } => self.ui_shape(*shape, *color),
         Part::Icon { glyph, size, color } => self.ui_glyph(*glyph, *size, *color),
      }
   }

   fn ui_panel(&self, panel: &Panel, plugin: usize) -> RawDiv {
      let mut d = self.flex(self.raw_div());
      if panel.look.flex_direction == Some(FlexDir::Column) {
         d = self.flex_col(d);
      }
      let shade = |color| self.ui_shade(color);
      if let Some(name) = &panel.scroll {
         d = self.with_id(d, name);
      }
      if panel.layer.is_some() {
         d = self.occlude(d);
      }
      d = self.style_div(d, |s| {
         s.apply_element_style(&panel.look);
         match panel.layer {
            Some(Layer::Shade) => {
               s.bg(self.pal.scrim_bg);
            },
            Some(Layer::Window) => {
               s.bg(self.pal.modal_bg);
               s.border_color(self.pal.modal_border);
            },
            Some(Layer::Clear) | None => {},
         }
         if panel.scroll.is_some() {
            s.overflow(OVERFLOW_HIDDEN, OVERFLOW_SCROLL);
         }
         if let Some(ground) = panel.ground {
            s.bg(shade(ground));
         }
         if let Some(line) = panel.line {
            s.border_color(shade(line));
         }
         if panel.press.is_some() || panel.drag.is_some() {
            s.cursor(CURSOR_POINTER);
         }
      });
      for child in &panel.children {
         // Skip what this version of Discord can't draw.
         let Some(div) = self.ui_div(child, plugin) else {
            continue;
         };
         d = if scrolls(child) {
            self.push_stateful_div(d, div)
         } else {
            self.push_div(d, div)
         };
      }
      let clicks = [(MouseButton::Left, panel.press), (MouseButton::Right, panel.right_press)];
      for (button, action) in clicks {
         let Some((action, inter_of)) = action.zip(self.sym.div_interactivity) else {
            continue;
         };
         // SAFETY: `d` is a complete `Div` and not laid out yet.
         let inter = unsafe { inter_of(&raw mut d) };
         if !inter.is_null() {
            // SAFETY: `inter` belongs to `d`.
            unsafe { crate::ui_tap::attach_press(inter, plugin, button, action) };
         }
      }
      if panel.drag.is_none() && panel.hover.is_none() && panel.area.is_none() && !panel.tells_place {
         return d;
      }
      if let Some(inter_of) = self.sym.div_interactivity {
         // SAFETY: `d` is a complete `Div` and not laid out yet.
         let inter = unsafe { inter_of(&raw mut d) };
         if !inter.is_null() {
            // SAFETY: `inter` belongs to `d`.
            unsafe { crate::ui_tap::attach_mouse(inter, plugin, panel) };
         }
      }
      d
   }

   /// A color with this opacity.
   fn ui_shade(&self, (color, opacity): (UiColor, f32)) -> [f32; 4] {
      let mut hsla = self.ui_color(color);
      hsla[3] *= opacity.clamp(0.0, 1.0);
      hsla
   }

   /// Square image from a file, `None` if this version of Discord can't do that.
   fn ui_file(
      &self,
      id: &'static str,
      path: &str,
      size: LengthVal,
      radius: LengthVal,
   ) -> Option<RawDiv> {
      if !crate::gpui::file_img::can_convert(path) {
         return None;
      }
      let (Some(from_url), Some(into_elem), Some(child_img), Some(st), Some(kind)) = (
         self.sym.img_from_url,
         self.sym.img_into_element,
         self.sym.div_child_img,
         self.sym.style,
         self.sym.img_file_kind,
      ) else {
         return None;
      };
      // SAFETY: `path` outlives the call and gets copied.
      let handle = unsafe { from_url(path.as_ptr(), path.len()) };
      // SAFETY: `handle` was just created, nothing else uses it.
      if handle.is_null() || !unsafe { crate::gpui::file_img::address_to_file(handle, path, kind) } {
         return None;
      }
      let round = ElementStyle {
         corner_radii: phencord_themes::CornerRadii {
            top_left:     Some(radius),
            top_right:    Some(radius),
            bottom_right: Some(radius),
            bottom_left:  Some(radius),
         },
         ..ElementStyle::default()
      };
      let mut raw_img = RawImg::zeroed();
      let mut parent = self.style_div(self.raw_div(), |s| s.flex_shrink(0.0));
      let mut out = RawDiv::zeroed();
      // SAFETY: the same calls as in `Builder::file_img`, and `id` is static.
      unsafe {
         into_elem(&raw mut raw_img, handle, id.as_ptr(), id.len());
         let mut style = StyleMut::new(raw_img.as_mut_ptr(), st);
         style.size(encode_length(size), encode_length(size));
         style.write_corner_radii(&round.corner_radii);
         style.overflow(OVERFLOW_HIDDEN, OVERFLOW_HIDDEN);
         child_img(&raw mut out, &raw mut parent, &raw mut raw_img);
      }
      Some(out)
   }

   fn ui_glyph(&self, glyph: Glyph, size: f32, color: UiColor) -> Option<RawDiv> {
      let path = glyphs::file(glyph, hsla_to_rgba_u32(self.ui_color(color))?)?;
      let size = LengthVal::DevicePx(size);
      self.ui_file(glyphs::id(glyph), &path, size, LengthVal::DevicePx(0.0))
   }

   /// Uses Discord's normal icon button for clicks, tooltip and keyboard, but makes
   /// its icon transparent and puts ours behind it.
   fn ui_glyph_button(&self, button: &GlyphButton, plugin: usize) -> Option<RawDiv> {
      let plain = || {
         self.ui_div(
            &Ui::IconButton {
               icon:     button.icon,
               fallback: button.fallback,
               tooltip:  button.tooltip.clone(),
               size:     button.size,
               color:    Some(button.color),
               action:   button.action,
            },
            plugin,
         )
      };
      // Without these Discord's icon would stay visible.
      let can_hide = self.sym.button_fg_off.is_some()
         && self.sym.button_icon_only_off.is_some()
         && icon_id(button.icon).is_some();
      let glyph = can_hide
         .then(|| self.ui_glyph(button.glyph, button.size * ICON_SCALE, button.color))
         .flatten();
      let Some(glyph) = glyph else {
         return plain();
      };
      let behind = self.style_div(self.flex(self.raw_div()), |s| {
         s.position(POSITION_ABSOLUTE);
         s.inset(0.0, 0.0, 0.0, 0.0);
         s.align_items(ALIGN_CENTER);
         s.justify_content(JUSTIFY_CENTER);
      });
      let behind = self.push_div(behind, glyph);
      let front = self.clickable_icon(button, plugin)?;
      let around = self.style_div(self.flex(self.raw_div()), |s| {
         s.position(POSITION_RELATIVE);
         s.flex_shrink(0.0);
         s.min_width(gpui_px(button.size));
         s.min_height(gpui_px(button.size));
      });
      let around = self.push_div(around, behind);
      Some(self.push_button(around, front))
   }

   fn clickable_icon(
      &self,
      button: &GlyphButton,
      plugin: usize,
   ) -> Option<crate::gpui::raw_div::RawButton> {
      let id = super::ui_button_element_id(plugin, button.action);
      let mut btn = self.icon_button_styled(
         &id,
         icon_id(button.icon),
         button.fallback,
         "",
         button.size,
         None,
         Some((TRANSPARENT, TRANSPARENT)),
         crate::gpui::actions::Action::Noop,
      );
      self.set_owned_label(&mut btn, &button.tooltip);
      self.set_click(&mut btn, plugin, button.action)?;
      Some(btn)
   }
}
