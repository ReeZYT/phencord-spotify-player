//! The line that is sung right now and the one after it.

use phencord_themes::{
   ElementStyle,
   FlexDir,
};

use super::{
   super::{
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
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

/// Always the same number of rows, so the player doesn't change its height in
/// the middle of a song.
const ROWS: usize = 3;
/// A long line continues in a second row.
const MAX_ROWS_PER_LINE: usize = 2;
const ROW: f32 = 18.0;
const FONT: f32 = 14.0;
/// Width of the player when Discord's sidebar has its default width.
const WIDTH: f32 = 312.0;
const MARGIN_TOP: f32 = 8.0;
/// Everything in this file together.
pub(super) const HEIGHT: f32 = MARGIN_TOP + ROWS as f32 * ROW;

/// Stands for the parts without singing.
const MUSIC: &str = "♪";

/// `None` if there are no lyrics for this song.
pub(super) fn lyrics(now: &NowPlaying, time: u64) -> Option<Ui> {
   let (current, next) = now.song().lyrics.as_ref()?.at(now.position(time));
   let current = if current.is_empty() { MUSIC } else { current };
   let mut rows: Vec<Ui> = text::wrap(current, FONT, WIDTH, MAX_ROWS_PER_LINE)
      .into_iter()
      .map(|row| line(row, FONT, ROW, 600.0, UiColor::Strong))
      .collect();
   let left = (ROWS - rows.len()).min(MAX_ROWS_PER_LINE);
   rows.extend(
      text::wrap(next, FONT, WIDTH, left)
         .into_iter()
         .map(|row| line(row, FONT, ROW, 400.0, UiColor::Muted)),
   );
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      width: FULL,
      height: px(ROWS as f32 * ROW),
      margin: edges(MARGIN_TOP, 0.0, 0.0, 0.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   Some(boxed(panel(look, rows)))
}
