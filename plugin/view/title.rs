//! The title of the song that plays. It moves if it's too long, see `marquee`.

use phencord_themes::{
   EdgeLengths,
   ElementStyle,
   LengthVal,
   OverflowVal,
   PositionVal,
};

use super::{
   super::{
      marquee,
      text,
   },
   style::{
      FULL,
      ZERO,
      boxed,
      edges,
      line,
      panel,
      px,
   },
   tokens::Font,
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

/// Wide enough for every title, or it would continue in a second line.
const ENDLESS: f32 = 8_000.0;

/// One line with at most this width.
pub(super) fn title(title: &str, font: Font, width: f32) -> Ui {
   if let Some(progress) = marquee::progress(title, font.size, width) {
      return moving(title, font, width, progress);
   }
   let fits = text::real_width(title, font.size) <= width;
   let text = if fits { title.to_owned() } else { text::fit(title, font.size, width) };
   line(text, font.size, font.height, font.weight, UiColor::Strong)
}

/// We can't ask Discord how wide the title is. But a length can be a part of the box
/// around it, and that is as wide as an invisible copy of the title in it.
fn moving(title: &str, font: Font, width: f32, progress: f32) -> Ui {
   let copy = |height| {
      let look = ElementStyle {
         padding: edges(0.0, marquee::GAP * font.size, 0.0, 0.0),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      boxed(panel(look, vec![line(title.to_owned(), font.size, height, font.weight, UiColor::Strong)]))
   };
   // The second one follows the first one, and at the end it's where that started.
   let copies = endless(Some(LengthVal::Fraction(-progress)));
   let around = ElementStyle {
      flex_shrink: Some(0.0),
      height: FULL,
      ..ElementStyle::default()
   };
   let around = panel(around, vec![copy(0.0), boxed(panel(copies, vec![copy(font.height), copy(font.height)]))]);
   let window = ElementStyle {
      width: px(width),
      max_width: FULL,
      height: px(font.height),
      flex_shrink: Some(0.0),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   boxed(panel(window, vec![boxed(panel(endless(ZERO), vec![boxed(around)]))]))
}

/// A row that starts there and never ends.
fn endless(left: Option<LengthVal>) -> ElementStyle {
   ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top: ZERO,
         left,
         ..EdgeLengths::default()
      },
      width: px(ENDLESS),
      height: FULL,
      ..ElementStyle::default()
   }
}
