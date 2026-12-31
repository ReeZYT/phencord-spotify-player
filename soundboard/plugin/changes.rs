//! What you can do with your sounds and folders.

use std::io;

use super::{
   board::{
      self,
      List,
      Named,
      Popup,
      board,
      save,
      tell,
   },
   files,
   texts::say,
   typing,
};
#[cfg(all(target_os = "windows", not(test)))] use super::dialogs;
use crate::plugins::spotify_player::{
   hotkeys::set_for_soundboard,
   kit::Corner,
   scroll,
   shortcuts::{
      ALT,
      CTRL,
      Keys,
   },
};

/// The 0 on the number pad, the others come after it.
const NUMPAD_0: u8 = 0x60;

/// A click on one of the lists on the left.
pub(super) fn open_list(index: usize) {
   typing::blur();
   let mut board = board();
   board.query.clear();
   if let Some(list) = board.lists().into_iter().nth(index) {
      board.list = list;
   }
   drop(board);
   scroll::leave();
}

pub(super) fn toggle_favorite(index: usize) {
   let mut board = board();
   let Some(id) = board.files.sounds.get(index).cloned() else {
      return;
   };
   if !board.saved.favorites.remove(&id) {
      board.saved.favorites.insert(id);
   }
   drop(board);
   save();
   apply_keys();
}

pub(super) fn was_played(id: &str) {
   board().saved.was_played(id);
   save();
}

pub(super) fn toggle_listening() {
   let mut board = board();
   board.saved.listens = !board.saved.listens;
   drop(board);
   save();
}

/// `step` is the position of the slider, from 0 to 100.
pub(super) fn set_own_volume(step: u64) {
   let mut board = board();
   board.saved.own_volume = step.min(100) as u16;
   board.saved.listens = true;
}

/// The menu of a sound.
pub(super) fn open_sound(index: usize, corner: Option<Corner>) {
   let mut board = board();
   if let Some(id) = board.files.sounds.get(index).cloned() {
      board.popup = Some((Popup::Sound(id), corner));
   }
}

/// The menu of a list, only folders have one.
pub(super) fn open_folder(index: usize, corner: Option<Corner>) {
   let mut board = board();
   if let Some(List::Folder(folder)) = board.lists().into_iter().nth(index) {
      board.popup = Some((Popup::Folder(folder), corner));
   }
}

pub(super) fn close_popup() {
   let popup = board().popup.take();
   if matches!(popup, Some((Popup::Keys(..), _))) {
      apply_keys();
   }
}

/// Goes from the menu of a sound to the next small window, at the same place.
pub(super) fn go_on(to: fn(String) -> Popup) {
   let mut board = board();
   if let Some((Popup::Sound(id), corner)) = board.popup.take() {
      board.popup = Some((to(id), corner));
   }
   drop(board);
   // The old ones would be used instead of chosen.
   apply_keys();
}

/// The sound or folder of the menu, closes it.
fn take_popup() -> Option<Popup> {
   board().popup.take().map(|(popup, _)| popup)
}

/// The sound of the menu, closes it.
pub(super) fn take_sound() -> Option<String> {
   match take_popup()? {
      Popup::Sound(id) | Popup::Move(id) | Popup::Keys(id, _) => Some(id),
      Popup::Folder(_) => None,
   }
}

pub(super) fn rename() {
   let named = match take_popup() {
      Some(Popup::Sound(id)) => Named::Sound(id),
      Some(Popup::Folder(folder)) => Named::Folder(folder),
      _ => return,
   };
   typing::name(named);
}

/// The same for the folder that is open.
pub(super) fn rename_opened() {
   let folder = board().folder().map(str::to_owned);
   if let Some(folder) = folder {
      typing::name(Named::Folder(folder));
   }
}

/// Creates it right away, so that only its name is missing.
pub(super) fn new_folder() {
   if let Some(folder) = done(files::create_folder(say("New folder"))) {
      let mut board = board();
      board.update(files::scan());
      board.list = List::Folder(folder.clone());
      board.query.clear();
      drop(board);
      typing::name(Named::Folder(folder));
   }
}

/// The new name was typed.
pub(super) fn set_name(named: Named, name: &str) {
   let Some(name) = files::clean_name(name) else {
      return;
   };
   match named {
      Named::Sound(id) => {
         if files::name_of(&id) != name {
            move_to(&id, files::folder_of(&id), &name);
         }
      },
      Named::Folder(folder) if folder != name => {
         let Some(new) = done(files::rename_folder(&folder, &name)) else {
            return;
         };
         let mut board = board();
         for id in board.positions(&List::Folder(folder.clone())) {
            let old = board.files.sounds[id].clone();
            let new = old.replacen(&folder, &new, 1);
            board.saved.rename(&old, &new);
         }
         if board.list == List::Folder(folder) {
            board.list = List::Folder(new);
         }
         drop(board);
         files_changed();
      },
      Named::Folder(_) => {},
   }
}

/// 0 is no folder, the others are the ones on the left.
pub(super) fn choose_folder(choice: usize) {
   let Some(id) = take_sound() else {
      return;
   };
   let folder = choice.checked_sub(1).and_then(|index| board().files.folders.get(index).cloned());
   if files::folder_of(&id) != folder.as_deref() {
      move_to(&id, folder.as_deref(), files::name_of(&id));
   }
}

fn move_to(id: &str, folder: Option<&str>, name: &str) {
   if let Some(new) = done(files::move_sound(id, folder, name)) {
      board().saved.rename(id, &new);
      files_changed();
   }
}

/// Puts it into the recycle bin. The sounds of a folder stay, they are in no folder then.
pub(super) fn delete() {
   match take_popup() {
      Some(Popup::Sound(id)) => {
         if files::path_of(&id).is_some_and(|path| recycle(&path)) {
            board().saved.forget(&id);
         } else {
            tell(say("That didn't work").to_owned());
         }
      },
      Some(Popup::Folder(folder)) => {
         let sounds: Vec<_> = {
            let board = board();
            board.positions(&List::Folder(folder.clone())).into_iter().map(|index| board.files.sounds[index].clone()).collect()
         };
         for id in sounds {
            let Some(new) = done(files::move_sound(&id, None, files::name_of(&id))) else {
               files_changed();
               return;
            };
            board().saved.rename(&id, &new);
         }
         if !files::sounds_dir(Some(&folder)).is_some_and(|path| recycle(&path)) {
            tell(say("That didn't work").to_owned());
         }
      },
      _ => return,
   }
   files_changed();
}

fn recycle(path: &std::path::Path) -> bool {
   #[cfg(all(target_os = "windows", not(test)))]
   return dialogs::recycle(path);
   #[cfg(not(all(target_os = "windows", not(test))))]
   return if path.is_dir() { std::fs::remove_dir(path) } else { std::fs::remove_file(path) }.is_ok();
}

/// Asks for files and copies them into the folder that is open.
pub(super) fn add_sounds() {
   #[cfg(all(target_os = "windows", not(test)))]
   {
      let folder = board().folder().map(str::to_owned);
      let started = std::thread::Builder::new().name("phencord-soundboard-add".to_owned()).spawn(move || {
         let paths = dialogs::choose_sounds(say("Add sounds"));
         let failed = files::add(&paths, folder.as_deref());
         files_changed();
         if failed > 0 {
            tell(super::texts::say_with("{} files didn't work", &failed.to_string()));
         }
         super::redraw();
      });
      if let Err(e) = started {
         log::warn!("soundboard: can't ask for files: {e}");
      }
   }
}

/// Shows the folder of the menu in the Explorer.
pub(super) fn show_in_explorer() {
   let Some(Popup::Folder(folder)) = take_popup() else {
      return;
   };
   let Some(dir) = files::sounds_dir(Some(&folder)) else {
      return;
   };
   if let Err(e) = std::process::Command::new("explorer.exe").arg(dir).spawn() {
      log::warn!("soundboard: could not open the folder: {e}");
   }
}

fn files_changed() {
   let files = files::scan();
   board().update(files);
   save();
   apply_keys();
}

fn done<T>(result: io::Result<T>) -> Option<T> {
   result
      .map_err(|e| {
         log::warn!("soundboard: could not change a file: {e}");
         tell(say("That didn't work").to_owned());
      })
      .ok()
}

/// Tells Windows which shortcuts we want: 0 stops everything, 1 to 9 are the favorites, and
/// then the ones of your own. `keys::on_hotkey` has the same order.
pub(super) fn apply_keys() {
   set_for_soundboard(super::keys::wanted(&board::board()).into_iter().map(|(keys, _)| keys).collect());
}

/// Ctrl, Alt and this number on the number pad.
pub(super) const fn on_numpad(number: usize) -> Keys {
   Keys {
      held: CTRL | ALT,
      key:  NUMPAD_0 + number as u8,
   }
}
