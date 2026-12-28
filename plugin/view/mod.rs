//! Layout of the player.
//!
//! ```text
//! head     cover | title, artist, album | fold arrow
//! lyrics   the current line and the next ones
//! bar      ------o---------------------
//! times    1:26                    3:42
//! buttons     shuffle  <<  ||  >>  repeat   volume
//! ```
//!
//! Folded it's only the head, with a play button in it.

mod bar;
mod buttons;
mod head;
mod lyrics;
mod style;
mod volume;

use bar::{
   bar,
   times,
};
#[cfg(test)] pub(super) use bar::PARTS;
pub(super) use bar::position_of;
use phencord_themes::{
   EdgeLengths,
   ElementStyle,
   FlexDir,
   LengthVal,
   PositionVal,
};
use style::{
   FULL,
   ZERO,
   boxed,
   edges,
   panel,
   px,
};

use super::{
   parts::Panel,
   state::NowPlaying,
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

// What was clicked, `on_ui_action` gets these as the key of the action.
pub(super) const SHUFFLE: u32 = 1;
pub(super) const PREVIOUS: u32 = 2;
pub(super) const TOGGLE: u32 = 3;
pub(super) const NEXT: u32 = 4;
pub(super) const REPEAT: u32 = 5;
pub(super) const FOLD: u32 = 6;
pub(super) const OPEN: u32 = 7;
/// Its argument is the part of the bar, see [`position_of`].
pub(super) const SEEK: u32 = 8;
/// Its argument is the volume in percent.
pub(super) const VOLUME: u32 = 9;
pub(super) const MUTE: u32 = 10;
/// Its argument is 1 while the mouse is on the volume and 0 afterwards.
pub(super) const VOLUME_HOVER: u32 = 11;

const PADDING: f32 = 12.0;
/// Thin line between the player and the name below it.
const DIVIDER: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Looks {
   pub(super) album:       bool,
   pub(super) folded:      bool,
   /// At least 1.
   pub(super) lyrics_rows: usize,
   /// Whether the volume slider is there, otherwise it's only the speaker.
   pub(super) volume_open: bool,
}

/// `time` is now in ms since 1970, it decides how far the bar is.
pub(super) fn player(now: &NowPlaying, time: u64, looks: Looks) -> Ui {
   let mut parts = vec![head::head(now, looks)];
   if !looks.folded {
      parts.extend(lyrics::lyrics(now, time, looks.lyrics_rows));
      if now.song().duration_ms > 0 {
         parts.push(bar(now, time));
         parts.push(times(now, time));
      }
      if now.song().can_control {
         parts.push(buttons::buttons(now, looks));
      }
   }
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      flex_shrink: Some(0.0),
      width: FULL,
      padding: edges(PADDING, PADDING, PADDING, PADDING),
      border_widths: EdgeLengths {
         bottom: Some(LengthVal::DevicePx(DIVIDER)),
         ..EdgeLengths::default()
      },
      ..ElementStyle::default()
   };
   boxed(Panel {
      line: Some((UiColor::Muted, 0.18)),
      ..panel(look, parts)
   })
}

/// Empty box with the height of the player.
///
/// Discord paints the background of its panel over the first child, so the
/// player would be invisible there. This keeps the space free at the top and
/// [`pinned`] puts the player over it as the last child.
pub(super) fn spacer(now: &NowPlaying, looks: Looks) -> Ui {
   // Buttons don't scale with Discord's zoom, everything else does.
   let (scaled, fixed) = if looks.folded {
      (head::SMALL_COVER, 0.0)
   } else {
      let song = now.song();
      let lyrics = if song.lyrics.is_some() { lyrics::height(looks.lyrics_rows) } else { 0.0 };
      let bar = if song.duration_ms > 0 { bar::HEIGHT } else { 0.0 };
      let (margin, buttons) = if song.can_control {
         (buttons::MARGIN_TOP, buttons::BUTTON)
      } else {
         (0.0, 0.0)
      };
      (head::COVER + lyrics + bar + margin, buttons)
   };
   let part = |height| {
      let look = ElementStyle {
         height,
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      boxed(panel(look, Vec::new()))
   };
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      part(px(scaled + 2.0 * PADDING)),
      part(Some(LengthVal::DevicePx(fixed + DIVIDER))),
   ]))
}

/// The player at the top of the panel, on top of the [`spacer`].
pub(super) fn pinned(now: &NowPlaying, time: u64, looks: Looks) -> Ui {
   let look = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top:    ZERO,
         right:  ZERO,
         left:   ZERO,
         bottom: None,
      },
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![player(now, time, looks)]))
}
