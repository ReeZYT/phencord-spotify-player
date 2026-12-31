//! Asks Windows for all shortcuts, the ones of the player and of the soundboard, and does
//! what they are for. `host/hotkeys` is the part that talks to Windows.

use std::sync::{
   Mutex,
   PoisonError,
};

use super::{
   keyboard,
   shortcuts::{
      Chosen,
      Keys,
      Shortcut,
      set_taken,
   },
   view,
};
use crate::plugins::soundboard;

/// The ones of the soundboard, Windows gets them after ours.
static OF_SOUNDBOARD: Mutex<Vec<Keys>> = Mutex::new(Vec::new());
static OURS: Mutex<Chosen> = Mutex::new([None; _]);

pub(super) fn set(chosen: Chosen) {
   *OURS.lock().unwrap_or_else(PoisonError::into_inner) = chosen;
   ask_windows();
}

/// Its position is what `soundboard::on_hotkey` gets.
pub(crate) fn set_for_soundboard(keys: Vec<Keys>) {
   *OF_SOUNDBOARD.lock().unwrap_or_else(PoisonError::into_inner) = keys;
   ask_windows();
}

fn ask_windows() {
   #[cfg(all(target_os = "windows", not(test)))]
   {
      let mut all = OURS.lock().unwrap_or_else(PoisonError::into_inner).to_vec();
      all.extend(OF_SOUNDBOARD.lock().unwrap_or_else(PoisonError::into_inner).iter().copied().map(Some));
      crate::ui_tap::set_hotkeys(all);
   }
}

/// These are used by another program already.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn on_taken(taken: Vec<usize>) {
   let of_soundboard = taken.iter().filter_map(|index| index.checked_sub(Shortcut::ALL.len()));
   soundboard::on_taken(of_soundboard.collect());
   set_taken(taken.into_iter().filter(|index| *index < Shortcut::ALL.len()).collect());
}

/// The keys of the shortcut at this position were pressed.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn on_hotkey(index: usize) {
   match Shortcut::ALL.get(index) {
      Some(Shortcut::Toggle) => keyboard::run(view::TOGGLE),
      Some(Shortcut::Next) => keyboard::run(view::NEXT),
      Some(Shortcut::Previous) => keyboard::run(view::PREVIOUS),
      Some(Shortcut::Louder) => keyboard::change_volume(true),
      Some(Shortcut::Quieter) => keyboard::change_volume(false),
      None => soundboard::on_hotkey(index - Shortcut::ALL.len()),
   }
}

/// Whether it does something again and again while the keys are held.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn repeats(index: usize) -> bool {
   matches!(Shortcut::ALL.get(index), Some(Shortcut::Louder | Shortcut::Quieter))
}
