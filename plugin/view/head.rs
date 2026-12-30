//! Top row: cover, title, artist, album, the button for the big player and the fold
//! arrow.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
   JustifyVal,
   OverflowVal,
};

use super::{
   super::{
      language::say,
      parts::{
         Glyph,
         Panel,
         Part,
      },
      state::NowPlaying,
      text,
   },
   EXPAND,
   FOLD,
   Looks,
   OPEN,
   buttons,
   style::{
      FULL,
      ZERO,
      boxed,
      line,
      panel,
      px,
      round,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

pub(super) const COVER: f32 = 48.0;
pub(super) const SMALL_COVER: f32 = 32.0;
/// Space for the title when Discord's sidebar has its default width.
const TITLE_WIDTH: f32 = 204.0;
const SMALL_TITLE_WIDTH: f32 = 180.0;

pub(super) fn head(now: &NowPlaying, looks: Looks) -> Ui {
   let side = if looks.folded { SMALL_COVER } else { COVER };
   let mut parts = vec![cover(now, side), words(now, looks)];
   if looks.folded && now.song().can_control {
      parts.push(buttons::toggle(now));
   }
   parts.push(buttons::button(EXPAND, 0, Glyph::Expand, "Playlists and search", false, 24.0));
   parts.push(fold_arrow(looks.folded));
   let row = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(8.0),
      height: px(side),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(row, parts))
}

/// The album cover, a click on it opens Spotify.
fn cover(now: &NowPlaying, side: f32) -> Ui {
   let picture = now.song().cover.as_ref().map(|path| {
      Part::File {
         id:     "phencord-player-cover",
         path:   path.clone(),
         size:   side,
         radius: 4.0,
      }
      .into()
   });
   let look = ElementStyle {
      width: px(side),
      height: px(side),
      flex_shrink: Some(0.0),
      corner_radii: round(4.0),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((UiColor::Muted, 0.2)),
      press: Some(UiAction::new(OPEN, 0)),
      ..panel(look, picture.into_iter().collect())
   })
}

/// Title, artist and album below each other.
fn words(now: &NowPlaying, looks: Looks) -> Ui {
   let song = now.song();
   let width = if looks.folded { SMALL_TITLE_WIDTH } else { TITLE_WIDTH };
   let title = text::fit(&song.title, 16.0, width);
   let mut lines = vec![line(title, 16.0, 19.0, 600.0, UiColor::Strong)];
   let mut add_small = |text: &str| {
      if !text.is_empty() {
         let text = text::fit(text, 12.0, width);
         lines.push(line(text, 12.0, 14.5, 400.0, UiColor::Muted));
      }
   };
   add_small(&song.artist);
   if looks.album && !looks.folded {
      add_small(&song.album);
   }
   let column = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      justify_content: Some(JustifyVal::Center),
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      min_width: ZERO,
      ..ElementStyle::default()
   };
   boxed(panel(column, lines))
}

fn fold_arrow(folded: bool) -> Ui {
   let (icon, fallback, tooltip) = if folded {
      ("ChevronSmallUp", "▴", "Show the whole player")
   } else {
      ("ChevronSmallDown", "▾", "Fold the player")
   };
   Ui::IconButton {
      icon,
      fallback,
      tooltip: say(tooltip).to_owned(),
      size: 24.0,
      color: None,
      action: UiAction::new(FOLD, 0),
   }
}
