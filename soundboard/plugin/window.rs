//! Opens and closes the window, and looks for new files while it's open.

use std::{
   collections::HashMap,
   sync::atomic::{
      AtomicBool,
      Ordering,
   },
   time::Duration,
};

use super::{
   board::board,
   changes,
   decode,
   files,
   redraw,
   typing,
};
use crate::plugins::spotify_player::{
   self,
   scroll,
};

const LOOK_AGAIN: Duration = Duration::from_secs(1);

/// Whether `watch` is running. It can still be there if the window opens again quickly.
static IS_WATCHING: AtomicBool = AtomicBool::new(false);

pub(super) fn toggle() {
   if board().is_open {
      close();
      return;
   }
   // Both use the same text field.
   spotify_player::give_up();
   let files = files::scan();
   let mut board = board();
   board.is_open = true;
   board.notice = None;
   board.update(files);
   drop(board);
   if IS_WATCHING.swap(true, Ordering::Relaxed) {
      return;
   }
   let thread = std::thread::Builder::new().name("phencord-soundboard-files".to_owned()).spawn(watch);
   if let Err(e) = thread {
      IS_WATCHING.store(false, Ordering::Relaxed);
      log::warn!("soundboard: can't look for new sounds: {e}");
   }
}

pub(super) fn close() {
   typing::leave_name();
   changes::close_popup();
   let mut board = board();
   if board.is_open {
      board.is_open = false;
      board.query.clear();
      board.dragged = None;
      drop(board);
      typing::blur();
      scroll::forget();
   }
}

/// Shows new files right away, until the window is closed.
fn watch() {
   while board().is_open {
      let files = files::scan();
      let mut board = board();
      if board.files != files {
         board.update(files);
         drop(board);
         changes::apply_keys();
         redraw();
      } else {
         drop(board);
      }
      find_lengths();
      std::thread::sleep(LOOK_AGAIN);
   }
   IS_WATCHING.store(false, Ordering::Relaxed);
}

/// How long the sounds are, that takes a moment for many of them.
fn find_lengths() {
   let mut found = 0;
   loop {
      let mut board = board();
      let lengths = board.lengths.get_or_insert_with(HashMap::new);
      let known: Vec<_> = lengths.keys().cloned().collect();
      let next = board.files.sounds.iter().find(|id| !known.contains(id)).cloned();
      let is_open = board.is_open;
      drop(board);
      let Some(id) = next.filter(|_| is_open) else {
         break;
      };
      let seconds = files::path_of(&id).and_then(|path| decode::seconds(&path));
      self::board().lengths.get_or_insert_with(HashMap::new).insert(id, seconds);
      found += 1;
      // The first ones can be seen already.
      if found == 20 {
         redraw();
      }
   }
   if found > 0 {
      redraw();
   }
}
