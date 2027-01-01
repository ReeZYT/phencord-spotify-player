//! How much space every part of the big player has. Discord can't tell us how wide
//! a text is allowed to be, so this has to know it before anything is drawn.

use super::super::{
   super::preferences::Widths,
   tokens::{
      BETWEEN,
      GAP,
      SPACE,
   },
};

pub(super) const WIDTH: f32 = 1200.0;
/// Share of Discord's window that it may use.
pub(super) const SHARE: f32 = 0.94;
/// Only the covers.
const NARROW_LISTS: f32 = 72.0;
/// Both sides get this narrow before one of them is gone.
const MIN_LISTS: f32 = 220.0;
const MIN_SIDE: f32 = 300.0;
/// Below this width there are only covers on the left.
const NARROW: f32 = 860.0;
/// The songs don't make sense with less than this.
const MIN_SONGS: f32 = 400.0;
/// Without this much for the texts there is no album in a row.
const MIN_WITH_ALBUM: f32 = 400.0;
/// The same for when it was added.
const MIN_WITH_ADDED: f32 = 540.0;
pub(super) const ADDED: f32 = 96.0;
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
   /// How wide the window is, `screen` is the width of Discord's window if we know it.
   pub(super) fn window(screen: Option<f32>, is_full: bool) -> f32 {
      match screen {
         Some(screen) if is_full => screen,
         Some(screen) => (screen * SHARE).min(WIDTH),
         None => WIDTH,
      }
   }

   /// `widths` are the ones that somebody has chosen, they can be too much for this window.
   pub(super) fn new(window: f32, widths: Widths, side: Opened) -> Self {
      let is_narrow = window < NARROW;
      // One pixel for the line on both sides.
      let space = window - 2.0 * BETWEEN - 2.0;
      let for_side = if side == Opened::No { 0.0 } else { MIN_SIDE + BETWEEN };
      let lists = if is_narrow {
         NARROW_LISTS
      } else {
         widths.lists.min(space - BETWEEN - MIN_SONGS - for_side).max(MIN_LISTS)
      };
      let rest = space - lists - BETWEEN;
      let beside = rest - BETWEEN - MIN_SONGS;
      let (songs, side) = match side {
         Opened::No => (rest, 0.0),
         _ if beside >= MIN_SIDE.min(widths.side) => {
            let side = widths.side.min(beside);
            (rest - side - BETWEEN, side)
         },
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

   /// For the title, the album and when it was added in a row. 0 means that it isn't there.
   pub(super) fn texts(&self, has_added: bool) -> [f32; 3] {
      let texts = self.songs - 4.0 * MARGIN - ROW_REST;
      if texts < MIN_WITH_ALBUM {
         return [texts.max(0.0), 0.0, 0.0];
      }
      let added = if has_added && texts >= MIN_WITH_ADDED { ADDED } else { 0.0 };
      let texts = if added > 0.0 { texts - added - GAP } else { texts };
      let album = texts * 0.38;
      [texts - album - GAP, album, added]
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn room(screen: Option<f32>, side: Opened) -> Room {
      Room::new(Room::window(screen, false), Widths::NORMAL, side)
   }

   #[test]
   fn everything_fits_into_the_window() {
      let widest = Widths {
         lists: 440.0,
         side:  640.0,
      };
      for widths in [Widths::NORMAL, widest] {
         for screen in [500.0, 700.0, 940.0, 1100.0, 1280.0, 1920.0, 2560.0] {
            for side in [Opened::No, Opened::IfItFits, Opened::Yes] {
               for is_full in [false, true] {
                  let window = Room::window(Some(screen), is_full);
                  let room = Room::new(window, widths, side);
                  let used = room.lists + room.songs + room.side;
                  assert!(window <= screen && used < window, "{screen}: {room:?}");
                  assert!(room.songs == 0.0 || room.songs >= 300.0, "{screen}: {room:?}");
                  let texts: f32 = room.texts(true).iter().sum();
                  assert!(texts <= room.songs, "{screen}: {room:?}");
               }
            }
         }
      }
   }

   #[test]
   fn hides_what_does_not_fit() {
      let wide = room(None, Opened::Yes);
      assert!(wide.songs > 0.0 && wide.side == Widths::NORMAL.side && !wide.is_narrow);
      let medium = room(Some(960.0), Opened::Yes);
      assert!(medium.songs == 0.0 && medium.side > Widths::NORMAL.side);
      assert_eq!(room(Some(960.0), Opened::IfItFits).side, 0.0);
      let narrow = room(Some(700.0), Opened::No);
      assert!(narrow.is_narrow && narrow.texts(true)[1] == 0.0);
      let [_, album, added] = room(None, Opened::No).texts(true);
      assert!(album > 0.0 && added > 0.0);
      assert_eq!(room(None, Opened::No).texts(false)[2], 0.0);
   }
}
