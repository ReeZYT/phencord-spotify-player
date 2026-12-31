//! How much space every part of the big player has. Discord can't tell us how wide
//! a text is allowed to be, so this has to know it before anything is drawn.

use super::super::tokens::{
   BETWEEN,
   GAP,
   SPACE,
};

pub(super) const WIDTH: f32 = 1200.0;
/// Share of Discord's window that it may use.
pub(super) const SHARE: f32 = 0.94;
const LISTS: f32 = 264.0;
/// Only the covers.
const NARROW_LISTS: f32 = 72.0;
const SIDE: f32 = 320.0;
/// Below this width there are only covers on the left.
const NARROW: f32 = 860.0;
/// The songs don't make sense with less than this.
const MIN_SONGS: f32 = 400.0;
/// Without this much for the texts there is no album in a row.
const MIN_WITH_ALBUM: f32 = 400.0;
/// Space next to the rows of a list, for the scrollbar.
pub(crate) const MARGIN: f32 = 8.0;
/// Number, cover, two buttons and the length, with the space between them.
const ROW_REST: f32 = 232.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super::super) struct Room {
   pub(super) lists:     f32,
   /// Whether there is only space for covers on the left.
   pub(super) is_narrow: bool,
   /// 0 if the right side is there instead of them.
   pub(super) songs:     f32,
   /// 0 if the right side is closed.
   pub(super) side:      f32,
}

/// How much of the right side is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super::super) enum Opened {
   No,
   /// Only if there is enough space next to the songs.
   IfItFits,
   Yes,
}

impl Room {
   /// `screen` is the width of Discord's window if we know it.
   pub(in super::super::super) fn new(screen: Option<f32>, side: Opened) -> Self {
      let window = screen.map_or(WIDTH, |screen| (screen * SHARE).min(WIDTH));
      let is_narrow = window < NARROW;
      let lists = if is_narrow { NARROW_LISTS } else { LISTS };
      // One pixel for the line on both sides.
      let rest = window - 2.0 * BETWEEN - 2.0 - lists - BETWEEN;
      let beside = rest - SIDE - BETWEEN;
      let (songs, side) = match side {
         Opened::No => (rest, 0.0),
         _ if beside >= MIN_SONGS => (beside, SIDE),
         Opened::IfItFits => (rest, 0.0),
         Opened::Yes => (0.0, rest),
      };
      Self {
         lists,
         is_narrow,
         songs,
         side,
      }
   }

   /// For the name of the opened list, `rest` is what else is in that row.
   pub(super) fn name(&self, rest: f32) -> f32 {
      (self.songs - rest - 4.0 * SPACE).max(0.0)
   }

   /// For the title and the album in a row, 0 means that there is no album.
   pub(super) fn texts(&self) -> [f32; 2] {
      let texts = self.songs - 4.0 * MARGIN - ROW_REST;
      if texts < MIN_WITH_ALBUM {
         return [texts.max(0.0), 0.0];
      }
      let album = texts * 0.36;
      [texts - album - GAP, album]
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn everything_fits_into_the_window() {
      for screen in [500.0, 700.0, 940.0, 1100.0, 1280.0, 1920.0] {
         for side in [Opened::No, Opened::IfItFits, Opened::Yes] {
            let room = Room::new(Some(screen), side);
            let used = room.lists + room.songs + room.side;
            assert!(used < screen * SHARE, "{screen}: {room:?}");
            assert!(room.songs == 0.0 || room.songs >= 300.0, "{screen}: {room:?}");
            let [title, album] = room.texts();
            assert!(title + album <= room.songs, "{screen}: {room:?}");
         }
      }
   }

   #[test]
   fn hides_what_does_not_fit() {
      let wide = Room::new(None, Opened::Yes);
      assert!(wide.songs > 0.0 && wide.side == SIDE && !wide.is_narrow);
      let medium = Room::new(Some(960.0), Opened::Yes);
      assert!(medium.songs == 0.0 && medium.side > SIDE);
      assert_eq!(Room::new(Some(960.0), Opened::IfItFits).side, 0.0);
      let narrow = Room::new(Some(700.0), Opened::No);
      assert!(narrow.is_narrow && narrow.texts()[1] == 0.0);
      assert!(Room::new(None, Opened::No).texts()[1] > 0.0);
   }
}
