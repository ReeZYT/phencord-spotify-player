//! What the big player shows: your lists, the opened one and the search results.

use std::{
   collections::HashMap,
   sync::Arc,
   time::{
      Duration,
      Instant,
   },
};

use super::{
   super::{
      account,
      state::Song,
   },
   menu::Menu,
   music::{
      Found,
      Kind,
      List,
      Load,
      Track,
      Tracks,
   },
   queue::Queue,
};

const NOTICE: Duration = Duration::from_secs(4);

/// A sentence that disappears by itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Notice {
   pub(in super::super) text: String,
   until:                     Instant,
}

impl Notice {
   pub(super) fn new(text: impl Into<String>) -> Self {
      Self {
         text:  text.into(),
         until: Instant::now() + NOTICE,
      }
   }

   pub(super) fn time_left(&self) -> Duration {
      self.until.saturating_duration_since(Instant::now())
   }
}

/// The songs of one list.
#[derive(Clone, Debug, Default)]
pub(in super::super) struct Contents {
   /// See [`List::version`].
   pub(super) version: String,
   /// The link that is played, and the one that Spotify saved in the list. Both
   /// are in here as keys. Shared, because the shelf is copied for every frame.
   pub(super) songs:   Arc<HashMap<String, String>>,
}

/// The window that asks which playlists a song should be in.
#[derive(Clone, Debug)]
pub(in super::super) struct Picker {
   pub(in super::super) track:   Track,
   /// Only shows playlists with this in their name.
   pub(in super::super) query:   String,
   /// Lists that will be changed by "Done", by their id.
   pub(in super::super) toggled: Vec<String>,
   pub(in super::super) corner:  Option<Corner>,
}

/// Where the lower right corner of the picker is, in pixels of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Corner {
   pub(in super::super) right:  f32,
   pub(in super::super) bottom: f32,
}

/// Which lists to show, on the left or of the search results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Filter {
   All,
   Songs,
   Playlists,
   Albums,
   Artists,
}

impl Filter {
   /// In the order of their buttons.
   pub(in super::super) const OWN: [Self; 3] = [Self::Playlists, Self::Albums, Self::Artists];
   pub(in super::super) const FOUND: [Self; 5] =
      [Self::All, Self::Songs, Self::Artists, Self::Albums, Self::Playlists];

   /// Those are only loaded when somebody wants to see them.
   pub(super) const fn kind_to_load(self) -> Option<Kind> {
      match self {
         Self::Albums => Some(Kind::Album),
         Self::Artists => Some(Kind::Artist),
         _ => None,
      }
   }

   pub(in super::super) fn has(self, kind: Kind) -> bool {
      match self {
         Self::All => true,
         Self::Songs => false,
         Self::Playlists => matches!(kind, Kind::Playlist | Kind::Liked),
         Self::Albums => kind == Kind::Album,
         Self::Artists => kind == Kind::Artist,
      }
   }
}

/// What is shown on the right side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Side {
   Playing,
   Lyrics,
   Queue,
   Info,
}

impl Side {
   /// In the order of their buttons.
   pub(in super::super) const ALL: [Self; 4] = [Self::Playing, Self::Lyrics, Self::Queue, Self::Info];
}

/// What the big player shows.
#[derive(Clone, Debug)]
pub(in super::super) struct Shelf {
   /// Your playlists and the liked songs.
   pub(in super::super) lists:  Load<Vec<List>>,
   /// Your albums and artists, `None` if nobody wanted to see them yet.
   pub(in super::super) albums:  Option<Load<Vec<List>>>,
   pub(in super::super) artists: Option<Load<Vec<List>>>,
   /// One of [`Filter::OWN`].
   pub(in super::super) shown: Filter,
   /// The opened list with its songs.
   pub(in super::super) opened: Option<(List, Load<Tracks>)>,
   /// Text in the search field. The results are shown as long as it's not empty.
   pub(in super::super) query:  String,
   pub(in super::super) found:  Load<Found>,
   /// One of [`Filter::FOUND`].
   pub(in super::super) found_shown: Filter,
   /// `None` while the right side is closed.
   pub(in super::super) side: Option<Side>,
   pub(in super::super) queue: Load<Queue>,
   /// What the last click did, or why it didn't work.
   pub(in super::super) notice: Option<Notice>,
   /// Path of the file for every cover, `None` if the download failed.
   pub(in super::super) covers: HashMap<String, Option<String>>,
   /// How far our own login is, playlists can only be changed with that.
   pub(in super::super) account: account::Status,
   /// Id of the account that is signed in.
   pub(in super::super) me: Option<String>,
   /// Which songs are in your lists, by the id of the list. Reading them takes a
   /// while, so some can be missing.
   pub(in super::super) contents: HashMap<String, Contents>,
   /// Only there while you choose playlists for a song.
   pub(in super::super) picker: Option<Picker>,
   /// The menu of a song.
   pub(in super::super) menu: Option<Menu>,
}

impl Shelf {
   pub(in super::super) fn empty() -> Self {
      Self {
         lists:  Load::Loading,
         albums: None,
         artists: None,
         shown: Filter::Playlists,
         opened: None,
         query:  String::new(),
         found:  Load::Loading,
         found_shown: Filter::All,
         side: Some(Side::Playing),
         queue: Load::Loading,
         notice: None,
         covers: HashMap::new(),
         account: account::Status::Off,
         me: None,
         contents: HashMap::new(),
         picker: None,
         menu: None,
      }
   }

   /// Whether songs can be added to playlists at all.
   pub(in super::super) const fn can_add(&self) -> bool {
      self.me.is_some()
   }

   pub(in super::super) fn can_change(&self, list: &List) -> bool {
      match list.kind {
         Kind::Liked => self.me.is_some(),
         Kind::Playlist => self.me.as_ref() == Some(&list.owner),
         Kind::Album | Kind::Artist => false,
      }
   }

   /// `None` if we haven't read this list yet.
   pub(in super::super) fn is_in(&self, list: &List, link: &str) -> Option<bool> {
      Some(self.contents.get(&list.id)?.songs.contains_key(link))
   }

   /// Whether the song is in any of your lists.
   pub(in super::super) fn is_saved(&self, link: &str) -> bool {
      self.contents.values().any(|contents| contents.songs.contains_key(link))
   }

   /// The next list whose songs we don't know, the short ones first.
   pub(super) fn unread(&self) -> Option<&List> {
      let lists = self.lists.ready().into_iter().flatten();
      let is_unread = |list: &&List| {
         let known = self.contents.get(&list.id);
         self.can_change(list) && known.is_none_or(|known| known.version != list.version)
      };
      lists.filter(is_unread).min_by_key(|list| list.count)
   }

   pub(in super::super) fn is_searching(&self) -> bool {
      !self.query.trim().is_empty()
   }

   /// The lists on the left.
   pub(in super::super) fn own(&self) -> &Load<Vec<List>> {
      let other = match self.shown {
         Filter::Albums => &self.albums,
         Filter::Artists => &self.artists,
         _ => return &self.lists,
      };
      other.as_ref().unwrap_or(&Load::Loading)
   }

   /// Lists that are in the middle: search results, or albums of an artist.
   pub(in super::super) fn results(&self) -> &[List] {
      if self.is_searching() {
         self.found.ready().map_or(&[], |found| &found.lists)
      } else {
         let tracks = self.opened.as_ref().and_then(|(_, tracks)| tracks.ready());
         tracks.map_or(&[], |tracks| &tracks.albums)
      }
   }

   /// The songs that are on the screen right now.
   pub(in super::super) fn tracks(&self) -> &[Track] {
      if self.is_searching() {
         self.found.ready().map_or(&[], |found| &found.tracks)
      } else {
         let tracks = self.opened.as_ref().and_then(|(_, tracks)| tracks.ready());
         tracks.map_or(&[], |tracks| &tracks.items)
      }
   }

   /// Position of the song in [`Self::tracks`].
   pub(in super::super) fn position_of(&self, song: &Song) -> Option<usize> {
      let tracks = self.tracks().iter().enumerate();
      let alike = tracks.filter_map(|(index, track)| Some((index, track.likeness(song)?)));
      // The last of the best ones wins here, and it should be the first.
      alike.rev().max_by_key(|&(_, likeness)| likeness).map(|(index, _)| index)
   }

   pub(in super::super) fn cover(&self, url: Option<&String>) -> Option<&String> {
      self.covers.get(url?)?.as_ref()
   }

   /// Every cover that isn't loaded yet, the most important ones first.
   pub(super) fn missing_covers(&self) -> Vec<String> {
      let lists = self.opened.iter().map(|(list, _)| list);
      let lists = lists
         .chain(self.results())
         .chain(self.own().ready().into_iter().flatten())
         .chain(self.lists.ready().into_iter().flatten());
      let queue = self.queue.ready().filter(|_| self.side == Some(Side::Queue));
      let mut missing: Vec<String> = Vec::new();
      for url in self
         .tracks()
         .iter()
         .chain(queue.into_iter().flat_map(Queue::tracks))
         .filter_map(|track| track.cover_url.as_ref())
         .chain(lists.filter_map(|list| list.cover_url.as_ref()))
      {
         if !self.covers.contains_key(url) && !missing.contains(url) {
            missing.push(url.clone());
         }
      }
      missing
   }
}

#[cfg(test)]
impl Shelf {
   /// As if we were signed in and had made all the playlists.
   pub(in super::super) fn owned_by_me(mut self) -> Self {
      self.me = Some("me".to_owned());
      let lists = match &mut self.lists {
         Load::Ready(lists) => lists.iter_mut(),
         _ => Default::default(),
      };
      for list in lists.chain(self.opened.iter_mut().map(|(list, _)| list)) {
         "me".clone_into(&mut list.owner);
      }
      self
   }
}
