//! What is shown while there is nothing to show: it's loading, there is nothing,
//! or something went wrong.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
   JustifyVal,
};

use super::{
   super::{
      super::{
         language::say,
         parts::{
            Glyph,
            Panel,
         },
         text,
      },
      RETRY,
      style::{
         FULL,
         boxed,
         edges,
         panel,
         px,
         round,
      },
      tokens::{
         BETWEEN,
         Font,
         GAP,
         SPACE,
         ground,
         radius,
      },
   },
   pieces::{
      icon,
      line_around,
      words,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const MAX_ROWS: usize = 4;

/// A text that continues in the next row, `width` is without the space around it.
pub(super) fn paragraph(text: &str, font: Font, width: f32, color: UiColor) -> Ui {
   let rows = text::wrap(say(text).split_inclusive(' '), font.size, width, MAX_ROWS);
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let rows = rows.into_iter().map(|row| words(row.concat().trim_end(), font, width * 2.0, color));
   boxed(panel(look, rows.collect()))
}

/// Gray boxes where the covers and texts will be.
pub(super) fn loading(rows: usize, cover: f32, width: f32) -> Ui {
   let gray = |width: f32, height: f32, radius: f32| {
      let look = ElementStyle {
         width: px(width),
         height: px(height),
         corner_radii: round(radius),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      boxed(Panel {
         ground: Some((UiColor::Muted, ground::FIELD)),
         ..panel(look, Vec::new())
      })
   };
   let text = (width - cover - GAP - 2.0 * SPACE).max(0.0);
   let row = |index: usize| {
      let lines = ElementStyle {
         flex_direction: Some(FlexDir::Column),
         row_gap: px(BETWEEN),
         ..ElementStyle::default()
      };
      // So it doesn't look like a table.
      let share = [0.55, 0.4, 0.5, 0.35][index % 4];
      let look = ElementStyle {
         align_items: Some(AlignVal::Center),
         column_gap: px(GAP),
         height: px(cover + GAP),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      boxed(panel(look, vec![
         gray(cover, cover, radius::COVER),
         boxed(panel(lines, vec![
            gray(text * share, 12.0, radius::COVER),
            gray(text * share * 0.6, 10.0, radius::COVER),
         ])),
      ]))
   };
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      padding: edges(4.0, SPACE, 0.0, SPACE),
      ..ElementStyle::default()
   };
   boxed(panel(look, (0..rows).map(row).collect()))
}

fn in_the_middle(glyph: Glyph, title: &str, about: &str, width: f32, button: Option<Ui>) -> Ui {
   let width = (width - 4.0 * SPACE).max(0.0);
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      align_items: Some(AlignVal::Center),
      justify_content: Some(JustifyVal::Center),
      row_gap: px(BETWEEN),
      flex_grow: Some(1.0),
      width: FULL,
      padding: edges(SPACE, SPACE, SPACE, SPACE),
      ..ElementStyle::default()
   };
   let mut parts = vec![
      icon(glyph, 32.0, UiColor::Muted),
      words(say(title), Font::HEADING, width, UiColor::Strong),
      paragraph(about, Font::TEXT, width, UiColor::Muted),
   ];
   parts.extend(button);
   boxed(panel(look, parts))
}

pub(super) fn empty(glyph: Glyph, title: &str, about: &str, width: f32) -> Ui {
   in_the_middle(glyph, title, about, width, None)
}

/// A button with a line around it.
pub(super) fn button(text: &str, press: UiAction) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      height: px(32.0),
      padding: edges(0.0, SPACE, 0.0, SPACE),
      corner_radii: round(SPACE),
      border_widths: line_around(),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      press: Some(press),
      line: Some((UiColor::Muted, 0.5)),
      ..panel(look, vec![words(say(text), Font::BUTTON, 260.0, UiColor::Strong)])
   })
}

/// With a button that tries it again.
pub(super) fn failed(why: &str, width: f32) -> Ui {
   let button = button("Try again", UiAction::new(RETRY, 0));
   in_the_middle(Glyph::Info, "That didn't work", why, width, Some(button))
}
