//! The line that is sung right now and the ones after it. The current word is
//! green.

use phencord_themes::{
   ElementStyle,
   FlexDir,
   OverflowVal,
};

use super::{
   super::{
      lyrics::Word,
      state::NowPlaying,
      text,
   },
   style::{
      FULL,
      boxed,
      edges,
      line,
      panel,
      px,
   },
   tokens::GREEN,
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

/// A long line continues in a second row.
const MAX_ROWS_PER_LINE: usize = 2;
const ROW: f32 = 18.0;
const FONT: f32 = 14.0;
/// Width of the player when Discord's sidebar has its default width.
pub(super) const WIDTH: f32 = 312.0;
const MARGIN_TOP: f32 = 8.0;
/// About as wide as a space in Discord's font.
const SPACE: f32 = 3.5;

/// Stands for the parts without singing.
const MUSIC: &str = "♪";

/// Everything in this file together. It only depends on the setting, so the
/// player doesn't change its height in the middle of a song.
pub(super) fn height(max_rows: usize) -> f32 {
   MARGIN_TOP + max_rows as f32 * ROW
}

/// `None` if there are no lyrics for this song. A line continues in the next row if
/// it's wider than `width`.
pub(super) fn lyrics(now: &NowPlaying, time: u64, max_rows: usize, width: f32) -> Option<Ui> {
   let position = now.position(time);
   let lyrics = now.song().lyrics.as_ref()?;
   let current = lyrics.current(position);
   let mut rows = if current.is_empty() {
      vec![line(MUSIC.to_owned(), FONT, ROW, 600.0, UiColor::Strong)]
   } else {
      current_line(current, position, max_rows, width)
   };
   for words in lyrics.following(position) {
      let left = max_rows - rows.len();
      if left == 0 {
         break;
      }
      let new_rows = wrap(words, left, width).into_iter();
      rows.extend(new_rows.map(|row| line(row.concat(), FONT, ROW, 400.0, UiColor::Muted)));
   }
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      width: FULL,
      height: px(max_rows as f32 * ROW),
      margin: edges(MARGIN_TOP, 0.0, 0.0, 0.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   Some(boxed(panel(look, rows)))
}

fn wrap(words: &[Word], max_rows: usize, width: f32) -> Vec<Vec<String>> {
   let words = words.iter().map(|word| word.text.as_str());
   text::wrap(words, FONT, width, max_rows.min(MAX_ROWS_PER_LINE))
}

/// Every word is an element of its own, so nothing moves when the colors
/// change.
fn current_line(words: &[Word], position: u64, max_rows: usize, width: f32) -> Vec<Ui> {
   let started = words.iter().filter(|word| word.at <= position).count();
   let color_of = |index: usize| {
      if index >= started {
         UiColor::Muted
      } else if index + 1 == started {
         GREEN
      } else {
         UiColor::Strong
      }
   };
   let mut index = 0;
   let mut row_of = |row: Vec<String>| {
      let words = row
         .into_iter()
         .map(|text| {
            index += 1;
            word(&text, color_of(index - 1))
         })
         .collect();
      let look = ElementStyle {
         width: FULL,
         height: px(ROW),
         flex_shrink: Some(0.0),
         overflow_x: Some(OverflowVal::Hidden),
         overflow_y: Some(OverflowVal::Hidden),
         ..ElementStyle::default()
      };
      boxed(panel(look, words))
   };
   wrap(words, max_rows, width).into_iter().map(&mut row_of).collect()
}

fn word(text: &str, color: UiColor) -> Ui {
   let trimmed = text.trim_end();
   let space = if trimmed.len() < text.len() {
      SPACE
   } else {
      0.0
   };
   let look = ElementStyle {
      margin: edges(0.0, space, 0.0, 0.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let text = line(trimmed.to_owned(), FONT, ROW, 600.0, color);
   boxed(panel(look, vec![text]))
}
