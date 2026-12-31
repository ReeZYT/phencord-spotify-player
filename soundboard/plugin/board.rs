//! Everything that the window shows: your sounds and folders, and what is open.
//! `changes` is what you can do with them.

use std::{
   collections::HashMap,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
   time::{
      Duration,
      Instant,
   },
};

use serde_json::Value;

use super::{
   files::{
      self,
      Files,
      folder_of,
      name_of,
   },
   redraw,
   saved::{
      NORMAL_VOLUME,
      Saved,
   },
};
use crate::plugins::{
   api::save_plugin_store_async,
   spotify_player::{
      kit::Corner,
      shortcuts::Keys,
      text::plain,
   },
};

/// The slider has 100 steps. Louder than its end makes no sense, by then almost everything
/// is as loud as Discord can send it.
const PERCENT_PER_STEP: u16 = 4;
/// How long a message stays there.
const NOTICE: Duration = Duration::from_secs(4);
/// The favorites with a shortcut on the number pad.
pub(super) const NUMBERED: usize = 9;

/// Which sounds are shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum List {
   All,
   Favorites,
   Recent,
   Folder(String),
}

/// What gets another name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Named {
   Sound(String),
   Folder(String),
}

/// The small windows on top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Popup {
   Sound(String),
   /// Asks for the new folder of this sound.
   Move(String),
   /// Asks for the keys of this sound, with the reason why the last ones didn't work.
   Keys(String, Option<&'static str>),
   Folder(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Sound {
   /// See `files`.
   pub(super) id:          String,
   pub(super) name:        String,
   pub(super) folder:      Option<String>,
   /// In percent.
   pub(super) volume:      u16,
   pub(super) is_favorite: bool,
   pub(super) keys:        Option<Keys>,
   /// 1 to 9 for the first favorites, unless the sound has its own keys.
   pub(super) number:      Option<usize>,
   pub(super) seconds:     Option<u32>,
}

pub(super) struct Board {
   pub(super) is_open:  bool,
   pub(super) files:    Files,
   pub(super) saved:    Saved,
   pub(super) list:     List,
   pub(super) query:    String,
   /// The new name so far.
   pub(super) naming:   Option<(Named, String)>,
   pub(super) popup:    Option<(Popup, Option<Corner>)>,
   /// `None` for files that can't be read.
   pub(super) lengths:  Option<HashMap<String, Option<u32>>>,
   /// The sound whose slider is held.
   pub(super) dragged:  Option<usize>,
   pub(super) notice:   Option<(String, Instant)>,
   /// Keys that another program already has.
   pub(super) taken:    Vec<Keys>,
}

static BOARD: Mutex<Board> = Mutex::new(Board {
   is_open: false,
   files:   Files { folders: Vec::new(), sounds: Vec::new() },
   saved:   Saved::DEFAULT,
   list:    List::All,
   query:   String::new(),
   naming:  None,
   popup:   None,
   lengths: None,
   dragged: None,
   notice:  None,
   taken:   Vec::new(),
});

pub(super) fn board() -> MutexGuard<'static, Board> {
   BOARD.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Board {
   pub(super) fn sound(&self, id: &str) -> Sound {
      let keys = self.saved.keys.get(id).copied();
      Sound {
         id: id.to_owned(),
         name: name_of(id).to_owned(),
         folder: folder_of(id).map(str::to_owned),
         volume: self.saved.volumes.get(id).copied().unwrap_or(NORMAL_VOLUME),
         is_favorite: self.saved.favorites.contains(id),
         keys,
         number: self.numbered().position(|other| other == id).map(|index| index + 1).filter(|_| keys.is_none()),
         seconds: self.lengths.as_ref().and_then(|lengths| *lengths.get(id)?),
      }
   }

   /// The favorites that the number pad plays.
   pub(super) fn numbered(&self) -> impl Iterator<Item = &String> {
      self.files.sounds.iter().filter(|id| self.saved.favorites.contains(*id)).take(NUMBERED)
   }

   /// Positions in `files.sounds`.
   pub(super) fn positions(&self, list: &List) -> Vec<usize> {
      let sounds = &self.files.sounds;
      let with = |is_in: &dyn Fn(&String) -> bool| {
         sounds.iter().enumerate().filter(|(_, id)| is_in(id)).map(|(index, _)| index).collect()
      };
      match list {
         List::All => (0..sounds.len()).collect(),
         List::Favorites => with(&|id| self.saved.favorites.contains(id)),
         List::Folder(folder) => with(&|id| folder_of(id) == Some(folder)),
         List::Recent => {
            self.saved.recent.iter().filter_map(|recent| sounds.iter().position(|id| id == recent)).collect()
         },
      }
   }

   /// What is in the middle right now. The search looks everywhere.
   pub(super) fn shown(&self) -> Vec<usize> {
      let query = plain(self.query.trim());
      if query.is_empty() {
         return self.positions(&self.list);
      }
      let is_hit = |index: &usize| plain(name_of(&self.files.sounds[*index])).contains(&query);
      self.positions(&List::All).into_iter().filter(is_hit).collect()
   }

   /// All lists on the left, `index` is the argument of a click.
   pub(super) fn lists(&self) -> Vec<List> {
      let folders = self.files.folders.iter().cloned().map(List::Folder);
      [List::All, List::Favorites, List::Recent].into_iter().chain(folders).collect()
   }

   /// The folder where new sounds go.
   pub(super) fn folder(&self) -> Option<&str> {
      match &self.list {
         List::Folder(folder) if self.query.is_empty() => Some(folder),
         _ => None,
      }
   }

   /// The files on the disk have changed.
   pub(super) fn update(&mut self, files: Files) {
      if matches!(&self.list, List::Folder(folder) if !files.folders.contains(folder)) {
         self.list = List::All;
      }
      self.files = files;
   }
}

pub(super) fn load(saved: &Value) {
   let files = files::scan();
   let mut board = board();
   board.saved = Saved::from_json(saved);
   board.update(files);
}

pub(super) fn save() {
   save_plugin_store_async(super::SPEC.id, board().saved.to_json());
}

/// The shortcuts also work before the window was ever open, so this looks again if the
/// file isn't there anymore.
pub(super) fn at(index: usize) -> Option<Sound> {
   let mut board = board();
   let id = board.files.sounds.get(index)?;
   if files::path_of(id).is_some_and(|path| path.exists()) {
      return Some(board.sound(id));
   }
   board.update(files::scan());
   None
}

/// In percent.
pub(super) fn volume(id: &str) -> u16 {
   board().saved.volumes.get(id).copied().unwrap_or(NORMAL_VOLUME)
}

/// `step` is the position of the slider, from 0 to 100.
pub(super) fn set_volume(index: usize, step: u64) {
   let mut board = board();
   if let Some(id) = board.files.sounds.get(index).cloned() {
      board.dragged = Some(index);
      board.saved.volumes.insert(id, step.min(100) as u16 * PERCENT_PER_STEP);
   }
}

/// Where the knob of the slider is, from 0 to 1.
pub(super) fn slider_position(volume: u16) -> f32 {
   (f32::from(volume) / f32::from(100 * PERCENT_PER_STEP)).min(1.0)
}

/// How loud you hear the sounds yourself, 1 is as loud as the others. `None` if you don't.
pub(super) fn own_gain() -> Option<f32> {
   let board = board();
   board.saved.listens.then(|| f32::from(board.saved.own_volume) / 100.0)
}

pub(crate) fn is_open() -> bool {
   board().is_open
}

pub(super) fn notice() -> Option<String> {
   let board = board();
   board.notice.as_ref().filter(|(_, since)| since.elapsed() < NOTICE).map(|(text, _)| text.clone())
}

/// Shows it for a moment.
pub(super) fn tell(text: String) {
   board().notice = Some((text, Instant::now()));
   let _ = std::thread::Builder::new().name("phencord-soundboard-notice".to_owned()).spawn(|| {
      std::thread::sleep(NOTICE + Duration::from_millis(50));
      redraw();
   });
   redraw();
}
