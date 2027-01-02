//! Opens and closes the window, its keys, and the clock of the preview.

use std::{
   sync::atomic::{
      AtomicBool,
      Ordering,
   },
   time::Duration,
};

use super::{
   activity::Input,
   changes,
   desk::{
      Source,
      desk,
      now,
   },
   pictures,
   redraw,
   typing,
};
use crate::plugins::{
   soundboard,
   spotify_player::{
      self,
      scroll,
   },
};

const TAB: usize = 0x09;
const ENTER: usize = 0x0D;
const ESCAPE: usize = 0x1B;

/// Whether `tick` is running. It can still be there if the window opens again quickly.
static IS_TICKING: AtomicBool = AtomicBool::new(false);

pub(super) fn toggle() {
   if desk().is_open {
      close();
   } else {
      open();
   }
}

pub(super) fn open() {
   if desk().is_open {
      return;
   }
   // All of them use the same text field.
   spotify_player::give_up();
   soundboard::give_up();
   pictures::try_again();
   let mut desk = desk();
   desk.is_open = true;
   desk.notice = None;
   desk.restart();
   drop(desk);
   if cfg!(test) || IS_TICKING.swap(true, Ordering::Relaxed) {
      return;
   }
   let thread = std::thread::Builder::new().name("phencord-rpc-preview".to_owned()).spawn(tick);
   if let Err(e) = thread {
      IS_TICKING.store(false, Ordering::Relaxed);
      log::warn!("better rpc: the preview has no clock: {e}");
   }
}

pub(crate) fn close() {
   let mut desk = desk();
   if desk.is_open {
      desk.is_open = false;
      desk.is_deleting = false;
      desk.query.clear();
      drop(desk);
      typing::leave();
      scroll::forget();
   }
}

/// The timer changes every second, and pictures are loaded a moment after their link was typed.
fn tick() {
   while desk().is_open {
      std::thread::sleep(Duration::from_millis(1000 - now() % 1000));
      redraw();
   }
   IS_TICKING.store(false, Ordering::Relaxed);
}

/// A key was pressed while the window is open. Returns whether nobody else should get it,
/// the text field needs most of them.
pub(crate) fn on_key(key: usize, has_shift: bool, is_held: bool) -> bool {
   let input = desk().typing;
   match key {
      TAB => {
         typing::go_on(has_shift);
      },
      ENTER if is_held => {},
      ENTER if input == Some(Input::Search) => open_first(),
      ENTER => typing::leave(),
      ESCAPE => {
         let is_searching = !desk().query.is_empty();
         if input == Some(Input::Search) || (input.is_none() && is_searching) {
            desk().query.clear();
            typing::leave();
         } else if input.is_some() {
            typing::leave();
         } else {
            close();
         }
      },
      _ => return input.is_none(),
   }
   redraw();
   true
}

/// The first one that was found.
fn open_first() {
   let first = {
      let desk = desk();
      let (own, games) = desk.found();
      own.first().map(|own| Source::Own(own.id)).or_else(|| games.first().map(|index| Source::Game(*index)))
   };
   if let Some(source) = first {
      typing::leave();
      changes::open(source);
   }
}
