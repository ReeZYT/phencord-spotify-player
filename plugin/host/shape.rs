//! Draws the curved lines of `effects::shapes`.

use phencord_themes::{
   EdgeLengths,
   ElementStyle,
   LengthVal,
   PositionVal,
};

use crate::{
   gpui::{
      builder::Builder,
      raw_div::RawDiv,
      style::{
         OVERFLOW_HIDDEN,
         POSITION_RELATIVE,
         gpui_px,
      },
   },
   plugins::{
      api::UiColor,
      spotify_player::effects::shapes::{
         self,
         Shape,
      },
   },
   theme_hook::hsla_to_rgba_u32,
   theme_paint::Screen,
};

impl Builder {
   /// A box that shows only one cell of the sheet.
   pub(super) fn ui_shape(&self, shape: Shape, color: (UiColor, f32)) -> Option<RawDiv> {
      /// Discord puts both ends of a picture on whole pixels. This keeps them away from
      /// the middle of one, or they might be rounded in different directions.
      const ASIDE: f32 = 0.04;
      let sheet = shape.sheet;
      let path = shapes::file(sheet, hsla_to_rgba_u32(self.ui_shade(color))?)?;
      let (scale, pixels) = Screen::now().map_or((1.0, 1.0), |screen| (screen.scale, screen.pixels()));
      let [width, height] = sheet.cell().map(|length| (length * pixels).round().max(1.0) / scale);
      let ([columns, rows], [column, row]) = (sheet.cells(), shape.cell);
      let all = ElementStyle {
         position: Some(PositionVal::Absolute),
         inset: EdgeLengths {
            top: Some(LengthVal::DevicePx(ASIDE - row as f32 * height)),
            left: Some(LengthVal::DevicePx(ASIDE - column as f32 * width)),
            ..EdgeLengths::default()
         },
         width: Some(LengthVal::DevicePx(columns as f32 * width)),
         height: Some(LengthVal::DevicePx(rows as f32 * height)),
         ..ElementStyle::default()
      };
      let (child_img, mut image) =
         self.prepare_pseudo_file_img_with(&path, &all, |s| s.apply_element_style(&all))?;
      let mut cell = self.style_div(self.raw_div(), |s| {
         s.position(POSITION_RELATIVE);
         s.flex_shrink(0.0);
         s.width(gpui_px(width));
         s.height(gpui_px(height));
         s.overflow(OVERFLOW_HIDDEN, OVERFLOW_HIDDEN);
      });
      let mut out = RawDiv::zeroed();
      // SAFETY: both are complete and not laid out yet, they are moved into `out`.
      unsafe { child_img(&raw mut out, &raw mut cell, &raw mut image) };
      Some(out)
   }
}
