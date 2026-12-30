//! Which songs are in your lists. Reading them takes many requests, so it's saved on
//! this PC and only the lists that have changed are read again.

use std::{
   collections::HashMap,
   fs,
   path::{
      Path,
      PathBuf,
   },
   sync::Arc,
};

use anyhow::Result;
use serde::{
   Deserialize,
   Serialize,
};

use super::{
   super::{
      cover,
      files,
   },
   List,
   Shelf,
};

/// The songs of one list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Contents {
   /// See [`List::version`].
   pub(super) version: String,
   /// The link that is played, and the one that Spotify saved in the list. Both
   /// are in here as keys. Shared, because the shelf is copied for every frame.
   pub(super) songs:   Arc<HashMap<String, String>>,
}

/// A list that we haven't read to the end yet. That can take a while.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Begun {
   pub(super) id:       String,
   pub(super) contents: Contents,
   /// How many songs come before the ones that are missing.
   pub(super) next:     u64,
}

impl Begun {
   pub(super) fn new(list: &List) -> Self {
      Self {
         id:       list.id.clone(),
         contents: Contents {
            version: list.version.clone(),
            ..Contents::default()
         },
         next:     0,
      }
   }
}

/// The contents of the lists of one account.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Known {
   /// Id of the account.
   pub(super) me:    Option<String>,
   /// By the id of the list. Some can be missing.
   pub(super) lists: HashMap<String, Contents>,
   pub(super) begun: Option<Begun>,
}

/// How it's saved, without the links that are in there twice.
#[derive(Serialize, Deserialize)]
struct Saved {
   me:    String,
   lists: HashMap<String, SavedList>,
   begun: Option<SavedBegun>,
}

#[derive(Serialize, Deserialize)]
struct SavedBegun {
   id:   String,
   list: SavedList,
   next: u64,
}

#[derive(Serialize, Deserialize)]
struct SavedList {
   version: String,
   songs:   Vec<String>,
   /// The ones that are played with another link than the one in the list.
   other:   HashMap<String, String>,
}

impl From<&Contents> for SavedList {
   fn from(contents: &Contents) -> Self {
      let (songs, other): (HashMap<_, _>, HashMap<_, _>) =
         contents.songs.iter().map(|(link, saved_as)| (link.clone(), saved_as.clone())).partition(|(link, saved_as)| link == saved_as);
      Self {
         version: contents.version.clone(),
         songs: songs.into_keys().collect(),
         other,
      }
   }
}

impl From<SavedList> for Contents {
   fn from(saved: SavedList) -> Self {
      let songs = saved.songs.into_iter().map(|link| (link.clone(), link));
      Self {
         version: saved.version,
         songs:   Arc::new(songs.chain(saved.other).collect()),
      }
   }
}

impl Known {
   /// Only keeps what still belongs to this account and these lists.
   pub(super) fn keep(&mut self, me: &str, lists: &[List]) {
      if self.me.as_deref() != Some(me) {
         self.me = Some(me.to_owned());
         self.lists.clear();
         self.begun = None;
      }
      // The liked songs have no id. They are missing if Spotify didn't answer.
      let is_there = |id: &String| id.is_empty() || lists.iter().any(|list| list.id == *id);
      self.lists.retain(|id, _| is_there(id));
      self.begun.take_if(|begun| !is_there(&begun.id));
   }
}

impl Shelf {
   /// `None` if we haven't read enough of this list yet.
   pub(in super::super) fn is_in(&self, list: &List, link: &str) -> Option<bool> {
      let known = &self.known;
      if known.begun.as_ref().is_some_and(|begun| begun.id == list.id && begun.contents.songs.contains_key(link)) {
         return Some(true);
      }
      Some(known.lists.get(&list.id)?.songs.contains_key(link))
   }

   /// Whether the song is in any of your lists.
   pub(in super::super) fn is_saved(&self, link: &str) -> bool {
      let begun = self.known.begun.iter().map(|begun| &begun.contents);
      self.known.lists.values().chain(begun).any(|contents| contents.songs.contains_key(link))
   }

   /// Your lists that we haven't read since they were changed.
   pub(super) fn unread(&self) -> impl Iterator<Item = &List> {
      let lists = self.lists.ready().into_iter().flatten();
      let is_unread = |list: &&List| {
         let known = self.known.lists.get(&list.id);
         self.can_change(list) && known.is_none_or(|known| known.version != list.version)
      };
      lists.filter(is_unread)
   }
}

fn file() -> Option<PathBuf> {
   // The tests must not change the one of whoever runs them.
   (!cfg!(test)).then(files::dir).flatten().map(|dir| dir.join("playlist-songs.json"))
}

pub(super) fn load() -> Known {
   file().map(|file| read(&file)).unwrap_or_default()
}

pub(super) fn save(known: &Known) {
   if let Some(Err(e)) = file().map(|file| write(&file, known)) {
      log::warn!("spotify player: could not save which songs are in the playlists: {e:#}");
   }
}

/// For after signing out.
pub(super) fn delete() {
   if let Some(file) = file().filter(|file| file.exists()) {
      if let Err(e) = fs::remove_file(file) {
         log::warn!("spotify player: could not delete which songs are in the playlists: {e}");
      }
   }
}

/// Empty if there is none, or if another version has written something else.
fn read(file: &Path) -> Known {
   let bytes = fs::read(file).unwrap_or_default();
   let Ok(saved) = serde_json::from_slice::<Saved>(&bytes) else {
      return Known::default();
   };
   Known {
      me:    Some(saved.me),
      lists: saved.lists.into_iter().map(|(id, list)| (id, list.into())).collect(),
      begun: saved.begun.map(|begun| {
         Begun {
            id:       begun.id,
            contents: begun.list.into(),
            next:     begun.next,
         }
      }),
   }
}

fn write(file: &Path, known: &Known) -> Result<()> {
   let Some(me) = known.me.clone() else {
      return Ok(());
   };
   let lists = known.lists.iter().map(|(id, contents)| (id.clone(), contents.into())).collect();
   let begun = known.begun.as_ref().map(|begun| {
      SavedBegun {
         id:   begun.id.clone(),
         list: (&begun.contents).into(),
         next: begun.next,
      }
   });
   cover::write(file, &serde_json::to_vec(&Saved { me, lists, begun })?)
}

#[cfg(test)]
mod tests {
   use super::{
      super::Kind,
      *,
   };

   #[test]
   fn survives_a_restart() {
      let file = std::env::temp_dir().join(format!("phencord-contents-{}.json", std::process::id()));
      assert_eq!(read(&file), Known::default());
      let songs = [("here", "saved"), ("saved", "saved"), ("a", "a")];
      let contents = Contents {
         version: "1".to_owned(),
         songs:   Arc::new(songs.map(|(link, saved_as)| (link.to_owned(), saved_as.to_owned())).into()),
      };
      let known = Known {
         me:    Some("me".to_owned()),
         lists: [("party".to_owned(), contents.clone())].into(),
         begun: Some(Begun {
            id: "long".to_owned(),
            contents,
            next: 50,
         }),
      };
      write(&file, &known).unwrap();
      assert_eq!(read(&file), known);
      fs::write(&file, "nonsense").unwrap();
      assert_eq!(read(&file), Known::default());
      fs::remove_file(&file).unwrap();
   }

   #[test]
   fn forgets_other_accounts_and_lists_that_are_gone() {
      let mut known = Known {
         me:    Some("me".to_owned()),
         lists: ["party", "gone"].map(|id| (id.to_owned(), Contents::default())).into(),
         begun: Some(Begun::new(&List::new(Kind::Playlist, "gone", "Gone"))),
      };
      let lists = [List::new(Kind::Playlist, "party", "Party")];
      known.keep("me", &lists);
      assert_eq!(known.lists.keys().collect::<Vec<_>>(), ["party"]);
      assert_eq!(known.begun, None);
      known.keep("somebody", &lists);
      assert!(known.lists.is_empty() && known.me.as_deref() == Some("somebody"));
   }
}
