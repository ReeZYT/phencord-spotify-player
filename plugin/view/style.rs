//! Small helpers so the layout code doesn't drown in `ElementStyle` fields.

use phencord_themes::{
   CornerRadii,
   EdgeLengths,
   ElementStyle,
   LengthVal,
   OverflowVal,
};

use super::super::parts::{
   Panel,
   Part,
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

pub(crate) const FULL: Option<LengthVal> = Some(LengthVal::Fraction(1.0));
pub(crate) const ZERO: Option<LengthVal> = Some(LengthVal::DevicePx(0.0));

/// A length in pixels that scales with Discord's zoom.
pub(crate) const fn px(length: f32) -> Option<LengthVal> {
   Some(LengthVal::Rem(length / 16.0))
}

pub(crate) const fn edges(top: f32, right: f32, bottom: f32, left: f32) -> EdgeLengths {
   EdgeLengths {
      top:    px(top),
      right:  px(right),
      bottom: px(bottom),
      left:   px(left),
   }
}

pub(crate) const fn round(radius: f32) -> CornerRadii {
   CornerRadii {
      top_left:     px(radius),
      top_right:    px(radius),
      bottom_right: px(radius),
      bottom_left:  px(radius),
   }
}

pub(crate) fn panel(look: ElementStyle, children: Vec<Ui>) -> Panel {
   Panel {
      look,
      children,
      ..Panel::default()
   }
}

pub(crate) fn boxed(panel: Panel) -> Ui {
   Part::Panel(panel).into()
}

/// A single line of text. Whatever doesn't fit is cut off instead of wrapping.
pub(crate) fn line(text: String, size: f32, height: f32, weight: f32, color: UiColor) -> Ui {
   let look = ElementStyle {
      font_size: px(size),
      font_weight: Some(weight),
      line_height: px(height),
      height: px(height),
      min_width: ZERO,
      flex_shrink: Some(0.0),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![Ui::text(text).color(color)]))
}
