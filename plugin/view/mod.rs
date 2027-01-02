//! Layout of the player, the big one is in `big`.
//!
//! ```text
//! head     cover | title, artist, album | big player, fold arrow
//!                                       | heart, plus
//! lyrics   the current line and the next ones
//! bar      ------o---------------------
//! times    1:26                    3:42
//! buttons  devices, activity  shuffle  <<  ||  >>  repeat  volume
//! ```
//!
//! If nothing is playing it's only the head and a play button. Folded it's only
//! the head, with a play button in it.

mod bar;
mod big;
mod buttons;
mod effects;
mod head;
mod lyrics;
mod style;
mod title;
mod tokens;
mod volume;

/// What the soundboard uses as well, so that both look the same.
pub(crate) mod kit {
   pub(crate) use super::super::library::Corner;
   pub(crate) use super::{
      SCROLL,
      big::{
         AnyTyping as Typing,
         Field,
         MARGIN,
         Row,
         SMALL_BUTTON,
         any_scroller,
         at_corner,
         centered,
         choice,
         column,
         cross,
         empty,
         field,
         ground_of,
         height_of_menu,
         icon,
         line_around,
         line_button,
         over_everything,
         pane,
         paragraph,
         plain_row,
         rest,
         round_button,
         small_button,
         small_heading,
         small_window,
         toast,
         typed,
         words,
      },
      buttons::button,
      style::*,
      tokens::{
         Font,
         BETWEEN,
         DARK,
         GAP,
         GREEN,
         HAIRLINE,
         PURPLE,
         RED,
         SPACE,
         WHITE,
         ground,
         radius,
      },
      volume::slider,
   };
}

use bar::{
   bar,
   times,
};
#[cfg(test)] pub(super) use bar::PARTS;
pub(super) use bar::position_of;
pub(super) use big::{
   MENU_WIDTH,
   menu_height,
   Scene,
   Typing,
   big,
   popup_alone,
   room_for,
};
use phencord_themes::{
   EdgeLengths,
   ElementStyle,
   FlexDir,
   LengthVal,
   PositionVal,
};
/// Space between the boxes in the big player.
pub(super) const GAP_BETWEEN: f32 = tokens::BETWEEN;
use style::{
   ZERO,
   boxed,
   edges,
   panel,
   px,
};

use super::{
   effects::BarStyle,
   library::Saved,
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
/// Opens the list of your devices.
pub(super) const DEVICES: u32 = 12;
// The big player. The argument is always the position in what is shown.
pub(super) const EXPAND: u32 = 13;
pub(super) const CLOSE: u32 = 14;
/// Click into the search field.
pub(super) const FOCUS: u32 = 15;
pub(super) const OPEN_LIST: u32 = 16;
pub(super) const OPEN_FOUND: u32 = 17;
pub(super) const PLAY_TRACK: u32 = 18;
pub(super) const PLAY_ALL: u32 = 19;
pub(super) const MORE: u32 = 20;
/// Empties the search field.
pub(super) const CLEAR: u32 = 21;
/// Plays an album or playlist from the search results.
pub(super) const PLAY_FOUND: u32 = 22;
pub(super) const SIGN_IN: u32 = 23;
/// Opens the picker for a song.
pub(super) const ADD: u32 = 24;
/// The same for the song at the bottom.
pub(super) const ADD_PLAYING: u32 = 25;
// The picker, see `library::picker`.
pub(super) const CANCEL: u32 = 26;
pub(super) const CHECK: u32 = 27;
pub(super) const SAVE: u32 = 28;
pub(super) const CREATE: u32 = 29;
// The menu of a song, for one in the middle, the one that plays, and one of the
// queue.
pub(super) const MENU: u32 = 30;
pub(super) const MENU_PLAYING: u32 = 31;
pub(super) const MENU_QUEUED: u32 = 32;
/// Its argument is the position in `library::Choice::ALL`.
pub(super) const CHOOSE: u32 = 33;
pub(super) const CLOSE_MENU: u32 = 34;
/// The heart of the song that plays.
pub(super) const LIKE: u32 = 35;
/// Plays one of the lists on the left, or pauses it.
pub(super) const PLAY_LIST: u32 = 36;
/// What is shown on the left, and which search results.
pub(super) const OWN_FILTER: u32 = 37;
pub(super) const FOUND_FILTER: u32 = 38;
pub(super) const PLAY_QUEUED: u32 = 39;
/// A line of the lyrics, its argument is when it starts.
pub(super) const LINE: u32 = 40;
pub(super) const RETRY: u32 = 41;
// The home page and the recent searches, the argument is `library::place`.
pub(super) const OPEN_ITEM: u32 = 42;
pub(super) const PLAY_ITEM: u32 = 43;
pub(super) const MENU_ITEM: u32 = 44;
/// Its argument is the position in `library::home::Part::ALL`.
pub(super) const SHOW_ALL: u32 = 45;
/// Removes one of the recent searches, or all of them.
pub(super) const FORGET: u32 = 46;
pub(super) const FORGET_ALL: u32 = 47;
pub(super) const LEAVE_RECENT: u32 = 48;
/// Moves the music, its argument is the position in the list of devices.
pub(super) const MOVE_TO: u32 = 49;
/// The scrollbar of a list, this plus one of the constants in `scroll`.
pub(crate) const SCROLL: u32 = 50;
/// Opens something on the right, this plus the position in `library::Side::ALL`.
/// Every button needs a key of its own, or Discord mixes them up.
pub(super) const SIDE: u32 = 60;
pub(super) const CLOSE_SIDE: u32 = 65;
pub(super) const HOME: u32 = 70;
// Your profile. The argument of these and `BAR_STYLE` is which button of it was clicked.
pub(super) const LANGUAGE: u32 = 71;
pub(super) const LOUDNESS: u32 = 72;
pub(super) const EXCLUSIVE: u32 = 73;
pub(super) const PROFILE: u32 = 74;
pub(super) const OPEN_PROFILE: u32 = 75;
pub(super) const SIGN_OUT: u32 = 76;
/// What the bar of the song looks like.
pub(super) const BAR_STYLE: u32 = 80;
/// Waits for the keys of this shortcut.
pub(super) const SHORTCUT: u32 = 81;
/// For its argument see `shortcuts::choose`.
pub(super) const SET_SHORTCUT: u32 = 82;
/// Saves the opened album, or follows the artist or podcast. Also takes that back.
pub(super) const KEEP: u32 = 83;
/// The field that looks for songs in the opened playlist.
pub(super) const FILTER: u32 = 84;
pub(super) const CLEAR_FILTER: u32 = 85;
/// Opens the menu with the ways to sort it.
pub(super) const SORT: u32 = 86;
/// Its argument is the position in `library::SortBy::ALL`.
pub(super) const SORT_BY: u32 = 87;
/// The menu of a playlist. 0 is the opened one, the others are one more than their
/// position on the left.
pub(super) const LIST_MENU: u32 = 88;
/// In that menu, `NAME` is the name itself.
pub(super) const RENAME: u32 = 89;
pub(super) const NAME: u32 = 94;
pub(super) const DELETE: u32 = 90;
/// Yes, really.
pub(super) const CONFIRM: u32 = 91;
/// The handle of a song that can be moved, and when that is let go.
pub(super) const GRAB: u32 = 92;
pub(super) const DROP: u32 = 93;
// Your friends, the argument is their id.
/// Plays the song that a friend has heard.
pub(super) const PLAY_HEARD: u32 = 77;
pub(super) const LISTEN_ALONG: u32 = 78;
pub(super) const OPEN_SPOTIFY: u32 = 79;
// The edges of the left and the right side, and when one of them is let go.
pub(super) const RESIZE_LISTS: u32 = 95;
pub(super) const RESIZE_SIDE: u32 = 96;
pub(super) const RESIZED: u32 = 97;
pub(super) const BACK: u32 = 98;
pub(super) const FORWARD: u32 = 99;
/// The number of a song, it plays right away.
pub(super) const PLAY_SIGN: u32 = 100;
// Names that lead somewhere. For `ARTIST_OF` and `ARTIST_QUEUED` the argument is
// `ARTISTS` times the position of the song, plus which one of its artists it is.
pub(super) const ARTIST_OF: u32 = 101;
pub(super) const ALBUM_OF: u32 = 102;
pub(super) const ARTIST_PLAYING: u32 = 103;
pub(super) const ALBUM_PLAYING: u32 = 104;
pub(super) const HEAD_ARTIST: u32 = 105;
pub(super) const ARTIST_QUEUED: u32 = 124;
pub(super) const ARTISTS: u64 = 100;
/// A heading above the songs, its argument is the position in `library::SortBy::ALL`.
pub(super) const SORT_COLUMN: u32 = 106;
// The field above your lists, their order, and a new playlist.
pub(super) const LIBRARY: u32 = 107;
pub(super) const CLEAR_LIBRARY: u32 = 108;
pub(super) const OWN_SORT: u32 = 109;
pub(super) const OWN_SORT_BY: u32 = 110;
pub(super) const NEW_LIST: u32 = 111;
/// The menu of something that the search has found.
pub(super) const LIST_MENU_FOUND: u32 = 112;
/// Its argument is the position in `library::ListChoice::ALL`.
pub(super) const CHOOSE_LIST: u32 = 113;
// The window for the description and the cover of a playlist.
pub(super) const DETAILS: u32 = 125;
pub(super) const ABOUT: u32 = 114;
pub(super) const VISIBILITY: u32 = 115;
pub(super) const SAVE_DETAILS: u32 = 116;
pub(super) const COVER: u32 = 117;
// The page of an artist: all songs, and all albums of one kind.
pub(super) const SHOW_SONGS: u32 = 118;
pub(super) const SHOW_SECTION: u32 = 119;
/// Opens what the music comes from.
pub(super) const OPEN_SOURCE: u32 = 120;
/// Makes the big player as large as Discord.
pub(super) const FULL: u32 = 121;
pub(super) const BIG_LYRICS: u32 = 122;
/// Its argument is 1 if others should see what you listen to.
pub(super) const ACTIVITY: u32 = 123;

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
   /// Whether it's for the big player.
   pub(super) big:         bool,
   pub(super) bar:         BarStyle,
   /// Whether others see what you listen to, `None` if we don't know it.
   pub(super) activity:    Option<bool>,
   /// `None` if nobody is signed in.
   pub(super) saved:       Option<Saved>,
}

/// `time` is now in ms since 1970, it decides how far the bar is.
pub(super) fn player(now: &NowPlaying, time: u64, looks: Looks) -> Ui {
   let mut parts = vec![head::head(now, looks)];
   if !looks.folded {
      parts.extend(lyrics::lyrics(now, time, looks.lyrics_rows, lyrics::WIDTH));
      if now.song().duration_ms > 0 {
         parts.push(bar(now, time, looks.bar));
         parts.push(times(now, time));
      }
      if now.song().can_control {
         parts.push(buttons::buttons(now, looks));
      }
   }
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      flex_shrink: Some(0.0),
      width: style::FULL,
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
      let bar = if song.duration_ms > 0 { bar::height(looks.bar) } else { 0.0 };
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
      width: style::FULL,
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
