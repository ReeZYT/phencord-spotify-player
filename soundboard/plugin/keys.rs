//! The shortcuts that work everywhere, and the keys in the window.

use std::sync::atomic::{
   AtomicBool,
   Ordering,
};

use super::{
   board::{
      Board,
      Popup,
      board,
      save,
   },
   changes::{
      self,
      on_numpad,
   },
   player,
   redraw,
   typing,
   window,
};
use crate::plugins::spotify_player::shortcuts::{
   Keys,
   Meaning,
   meaning,
};

const ENTER: usize = 0x0D;
const ESCAPE: usize = 0x1B;

/// Whether the plugin and its setting are on.
static ARE_WANTED: AtomicBool = AtomicBool::new(false);

pub(super) fn set_wanted(are_wanted: bool) {
   ARE_WANTED.store(are_wanted, Ordering::Relaxed);
   changes::apply_keys();
}

/// All shortcuts and their sounds, `None` stops everything. Empty while keys are chosen.
pub(super) fn wanted(board: &Board) -> Vec<(Keys, Option<String>)> {
   if !ARE_WANTED.load(Ordering::Relaxed) || matches!(board.popup, Some((Popup::Keys(..), _))) {
      return Vec::new();
   }
   let own: Vec<_> = board.saved.keys.iter().filter(|(id, _)| board.files.sounds.contains(id)).collect();
   let is_free = |keys: &Keys| own.iter().all(|(_, other)| *other != keys);
   let favorites = board.numbered().enumerate().map(|(index, id)| (on_numpad(index + 1), Some(id.clone())));
   let fixed = [(on_numpad(0), None)].into_iter().chain(favorites).filter(|(keys, _)| is_free(keys));
   fixed.chain(own.iter().map(|(id, keys)| (**keys, Some((*id).clone())))).collect()
}

/// The shortcut at this position was pressed, no matter which program is in front.
pub(crate) fn on_hotkey(index: usize) {
   let pressed = wanted(&board()).into_iter().nth(index);
   match pressed {
      Some((_, Some(id))) => player::play(&id, false),
      Some((_, None)) => player::stop_all(),
      None => return,
   }
   redraw();
}

/// Another program already has the shortcuts at these positions.
pub(crate) fn on_taken(indexes: Vec<usize>) {
   let mut board = board();
   let wanted = wanted(&board);
   let taken: Vec<_> = indexes.into_iter().filter_map(|index| Some(wanted.get(index)?.0)).collect();
   if board.taken != taken && !wanted.is_empty() {
      board.taken = taken;
      drop(board);
      redraw();
   }
}

pub(crate) fn is_recording() -> bool {
   matches!(board().popup, Some((Popup::Keys(..), _)))
}

/// Keys were pressed while a sound waits for them.
pub(crate) fn on_recorded(keys: Keys) {
   let mut board = board();
   let Some((Popup::Keys(id, problem), _)) = &mut board.popup else {
      return;
   };
   let id = id.clone();
   match meaning(keys) {
      Meaning::Wait => return,
      Meaning::Wrong(why) => {
         *problem = Some(why);
         drop(board);
      },
      Meaning::Cancel => {
         drop(board);
         changes::close_popup();
      },
      Meaning::Remove | Meaning::Take => {
         let keys = Some(keys).filter(|keys| meaning(*keys) == Meaning::Take);
         board.saved.set_keys(&id, keys);
         drop(board);
         changes::close_popup();
         save();
      },
   }
   redraw();
}

/// A key was pressed while the window is open. Returns whether nobody else should get it,
/// the text field needs most of them.
pub(crate) fn on_key(key: usize, is_held: bool) -> bool {
   let is_naming = board().naming.is_some();
   match key {
      ENTER if is_held => {},
      ENTER if is_naming => typing::leave_name(),
      // Plays the first one that was found.
      ENTER if typing::is_typing() => {
         let first = {
            let board = board();
            board.shown().first().map(|index| board.files.sounds[*index].clone())
         };
         if let Some(id) = first {
            player::play(&id, false);
         }
      },
      ESCAPE => {
         let has_popup = board().popup.is_some();
         if has_popup {
            changes::close_popup();
         } else if is_naming {
            typing::cancel_name();
         } else if typing::is_typing() || !board().query.is_empty() {
            typing::clear();
            typing::blur();
         } else {
            window::close();
         }
      },
      _ => return !typing::is_typing(),
   }
   redraw();
   true
}
