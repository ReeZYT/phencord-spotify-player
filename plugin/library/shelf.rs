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
      friends,
      language::say,
      state::Song,
   },
   devices::Devices,
   home::{
      self,
      Home,
   },
   menu::Menu,
   music::{
      Found,
      Item,
      Kind,
      List,
      Load,
      Track,
      Tracks,
   },
   page::{
      Filter,
      Page,
      Side,
   },
   profile::Profile,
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
         text:  say(&text.into()).to_owned(),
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
   /// Then it's the lower left corner instead, and `right` doesn't matter.
   pub(in super::super) left:   Option<f32>,
   pub(in super::super) right:  f32,
   pub(in super::super) bottom: f32,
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
   /// The recent searches or your profile, on top of the opened list.
   pub(in super::super) on_top: Option<Page>,
   pub(in super::super) home: Home,
   /// The part of the home page that shows everything.
   pub(in super::super) expanded: Option<home::Part>,
   /// What you have searched for before, the newest one first.
   pub(in super::super) history: Vec<Item>,
   /// Whether something was clicked that this search has found.
   pub(in super::super) has_clicked_result: bool,
   /// The liked songs were the last thing that was played here.
   pub(in super::super) plays_liked: bool,
   /// The opened list with its songs. Without one it's the home page.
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
   /// Your name and picture, from any of the logins.
   pub(in super::super) profile: Option<Profile>,
   /// Id of the account that is signed in.
   pub(in super::super) me: Option<String>,
   /// Which songs are in your lists, by the id of the list. Reading them takes a
   /// while, so some can be missing.
   pub(in super::super) contents: HashMap<String, Contents>,
   /// Only there while you choose playlists for a song.
   pub(in super::super) picker: Option<Picker>,
   /// The menu of a song.
   pub(in super::super) menu: Option<Menu>,
   /// The window with your devices.
   pub(in super::super) devices: Option<Devices>,
   /// Somebody has moved the music to another device than Discord.
   pub(in super::super) is_moved: bool,
}

impl Shelf {
   pub(in super::super) fn empty() -> Self {
      Self {
         lists:  Load::Loading,
         albums: None,
         artists: None,
         shown: Filter::Playlists,
         on_top: None,
         home: Home::default(),
         expanded: None,
         history: Vec::new(),
         has_clicked_result: false,
         plays_liked: false,
         opened: None,
         query:  String::new(),
         found:  Load::Loading,
         found_shown: Filter::All,
         side: Some(Side::Playing),
         queue: Load::Loading,
         notice: None,
         covers: HashMap::new(),
         account: account::Status::Off,
         profile: None,
         me: None,
         contents: HashMap::new(),
         picker: None,
         menu: None,
         devices: None,
         is_moved: false,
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
      match self.page() {
         Page::Found => self.found.ready().map_or(&[], |found| &found.lists),
         Page::Opened => self.opened_tracks().map_or(&[], |tracks| &tracks.albums),
         _ => &[],
      }
   }

   /// The songs that are on the screen right now.
   pub(in super::super) fn tracks(&self) -> &[Track] {
      match self.page() {
         Page::Found => self.found.ready().map_or(&[], |found| &found.tracks),
         Page::Opened => self.opened_tracks().map_or(&[], |tracks| &tracks.items),
         _ => &[],
      }
   }

   fn opened_tracks(&self) -> Option<&Tracks> {
      self.opened.as_ref()?.1.ready()
   }

   /// Songs and lists on the home page and in the recent searches.
   fn items(&self) -> Vec<&Item> {
      match self.page() {
         Page::Home => self.home.parts().flat_map(|(.., items)| items).collect(),
         Page::Recent => self.history.iter().chain(self.home.items(home::Part::Recent)).collect(),
         _ => Vec::new(),
      }
   }

   /// Position of the song in [`Self::tracks`].
   pub(in super::super) fn position_of(&self, song: &Song) -> Option<usize> {
      let tracks = self.tracks().iter().enumerate();
      let alike = tracks.filter_map(|(index, track)| Some((index, track.likeness(song)?)));
      // The last of the best ones wins here, and it should be the first.
      alike.rev().max_by_key(|&(_, likeness)| likeness).map(|(index, _)| index)
   }

   /// Who the song is by, for when Spotify only says what it's called.
   pub(super) fn artist_of(&self, song: &Song) -> Option<String> {
      let queued = self.queue.ready().into_iter().flat_map(Queue::tracks);
      let items = self.home.parts().flat_map(|(.., items)| items).chain(&self.history);
      let songs = items.filter_map(|item| if let Item::Song(track) = item { Some(track) } else { None });
      let tracks = self.tracks().iter().chain(queued).chain(songs);
      let mut known = tracks.filter(|track| !track.artist.is_empty());
      known.find(|track| track.likeness(song).is_some()).map(|track| track.artist.clone())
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
      let friends = if self.side == Some(Side::Friends) { friends::pictures() } else { Vec::new() };
      let songs = self.tracks().iter().chain(queue.into_iter().flat_map(Queue::tracks));
      let urls = songs
         .filter_map(|track| track.cover_url.as_ref())
         .chain(self.profile.iter().filter_map(|profile| profile.picture.as_ref()))
         .chain(&friends)
         .chain(self.items().into_iter().filter_map(Item::cover_url))
         .chain(lists.filter_map(|list| list.cover_url.as_ref()));
      let mut missing: Vec<String> = Vec::new();
      for url in urls {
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
