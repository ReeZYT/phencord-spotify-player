//! What you have searched for before. Spotify has such a list too, but it doesn't
//! tell other apps what is in it. So this is our own one, only on this PC.

use std::{
   fs,
   path::{
      Path,
      PathBuf,
   },
};

use anyhow::Result;

use super::{
   super::{
      cover,
      files,
   },
   Item,
   Job,
   Shelf,
};

const MAX: usize = 30;

/// Nothing can be in there twice.
pub(super) fn add(history: &mut Vec<Item>, item: Item) {
   history.retain(|other| !other.is_same(&item));
   history.insert(0, item);
   history.truncate(MAX);
}

impl Shelf {
   /// Puts it at the top of the recent searches.
   pub(super) fn remember(&mut self, item: Item) -> Job {
      add(&mut self.history, item);
      Job::SaveHistory
   }

   /// Has to be called before the search field is emptied. Remembers the words if
   /// nothing of what they found was clicked, that would be in the list otherwise.
   pub(super) fn finish_search(&mut self) -> Option<Job> {
      let words = self.query.trim();
      let has_found = self.found.ready().is_some_and(|found| !found.tracks.is_empty() || !found.lists.is_empty());
      // Somebody who deletes every letter doesn't want to remember the first one.
      let is_worth_it = words.chars().count() > 1 && has_found && !self.has_clicked_result;
      let item = is_worth_it.then(|| Item::Search(words.to_owned()))?;
      Some(self.remember(item))
   }
}

fn file() -> Option<PathBuf> {
   // The tests must not change the one of whoever runs them.
   (!cfg!(test)).then(files::dir).flatten().map(|dir| dir.join("search-history.json"))
}

pub(super) fn load() -> Vec<Item> {
   file().map(|file| read(&file)).unwrap_or_default()
}

pub(super) fn save(history: &[Item]) {
   if let Some(Err(e)) = file().map(|file| write(&file, history)) {
      log::warn!("spotify player: could not save the recent searches: {e:#}");
   }
}

/// Empty if there is none, or if another version has written something else.
fn read(file: &Path) -> Vec<Item> {
   let bytes = fs::read(file).unwrap_or_default();
   serde_json::from_slice(&bytes).unwrap_or_default()
}

fn write(file: &Path, history: &[Item]) -> Result<()> {
   cover::write(file, &serde_json::to_vec(history)?)
}

#[cfg(test)]
mod tests {
   use super::{
      super::{
         Kind,
         List,
         Track,
      },
      *,
   };

   #[test]
   fn the_newest_one_is_first() {
      let song = |name: &str| Item::Song(Track::for_tests(name));
      let mut history = Vec::new();
      for name in ["a", "b", "a"] {
         add(&mut history, song(name));
      }
      assert_eq!(history, [song("a"), song("b")]);
      for index in 0..50 {
         add(&mut history, song(&index.to_string()));
      }
      assert_eq!((history.len(), &history[0]), (MAX, &song("49")));
   }

   #[test]
   fn survives_a_restart() {
      let file = std::env::temp_dir().join(format!("phencord-searches-{}.json", std::process::id()));
      assert!(read(&file).is_empty());
      let history = vec![
         Item::Song(Track::for_tests("a")),
         Item::List(List::new(Kind::Artist, "1", "Somebody")),
      ];
      write(&file, &history).unwrap();
      assert_eq!(read(&file), history);
      fs::write(&file, "nonsense").unwrap();
      assert!(read(&file).is_empty());
      fs::remove_file(&file).unwrap();
   }
}
