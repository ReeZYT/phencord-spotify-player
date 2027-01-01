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
   PAGE,
   super::{
      account,
      friends,
      language::say,
      scroll,
      state::Song,
   },
   contents::Known,
   devices::Devices,
   dialog::Dialog,
   name::NewName,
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
      Section,
      Track,
      Tracks,
   },
   mark::Marked,
   order::Order,
   page::{
      Filter,
      Page,
      Side,
   },
   profile::Profile,
   queue::Queue,
   travel::Spot,
};

const NOTICE: Duration = Duration::from_secs(4);
/// Covers of so many songs are loaded before somebody scrolls there.
const FURTHER: usize = 20;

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

/// The window that asks which playlists some songs should be in.
#[derive(Clone, Debug)]
pub(in super::super) struct Picker {
   /// At least one.
   pub(in super::super) tracks:  Vec<Track>,
   /// Only shows playlists with this in their name.
   pub(in super::super) query:   String,
   /// Lists that will be changed by "Done", by their id.
   pub(in super::super) toggled: Vec<String>,
   pub(in super::super) corner:  Option<Corner>,
}

/// Where the lower right corner of the picker is, in pixels of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Corner {
   /// Then it's the lower left corner instead, and `right` doesn't matter.
   pub(crate) left:   Option<f32>,
   pub(crate) right:  f32,
   pub(crate) bottom: f32,
}

/// What the big player shows.
#[derive(Clone, Debug)]
pub(in super::super) struct Shelf {
   /// Your playlists and the liked songs.
   pub(in super::super) lists:  Load<Vec<List>>,
   /// Your albums, artists and podcasts, `None` if nobody wanted to see them yet.
   pub(in super::super) albums:  Option<Load<Vec<List>>>,
   pub(in super::super) artists: Option<Load<Vec<List>>>,
   pub(in super::super) shows:   Option<Load<Vec<List>>>,
   /// Whether an album is saved, or an artist or podcast followed, by its link.
   pub(in super::super) kept:    HashMap<String, bool>,
   /// One of [`Filter::OWN`].
   pub(in super::super) shown: Filter,
   /// Your profile, instead of the opened list.
   pub(in super::super) on_top: Option<Page>,
   /// The window below the search field, see [`Self::shows_recent`].
   pub(in super::super) is_recent_open: bool,
   pub(in super::super) home: Home,
   /// The part of the home page that shows everything.
   pub(in super::super) expanded: Option<home::Part>,
   /// What you have searched for before, the newest one first.
   pub(in super::super) history: Vec<Item>,
   /// Whether something was clicked that this search has found.
   pub(in super::super) has_clicked_result: bool,
   /// Id of the list that was played last, if Spotify only knows its songs and not
   /// the list. The liked songs have an empty one.
   pub(in super::super) played_from: Option<String>,
   /// The opened list with its songs. Without one it's the home page.
   pub(in super::super) opened: Option<(List, Load<Tracks>)>,
   /// Which of its songs are shown, and how they are sorted.
   pub(in super::super) order:  Order,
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
   /// Which songs are in your lists.
   pub(in super::super) known: Known,
   /// Whether that has to be saved.
   pub(in super::super) knows_more: bool,
   /// Only there while you choose playlists for a song.
   pub(in super::super) picker: Option<Picker>,
   /// The menu of a song.
   pub(in super::super) menu: Option<Menu>,
   /// The menu of a playlist, or what that has opened.
   pub(in super::super) dialog: Option<Dialog>,
   /// Only there while somebody changes the name of a playlist.
   pub(in super::super) new_name: Option<NewName>,
   /// When songs of this list were moved for the last time.
   pub(in super::super) moved: Option<(List, Instant)>,
   /// The window with your devices.
   pub(in super::super) devices: Option<Devices>,
   /// Somebody has moved the music to another device than Discord.
   pub(in super::super) is_moved: bool,
   /// What was shown before, and what was left by going back. The newest one is last.
   pub(in super::super) past:   Vec<Arc<Spot>>,
   pub(in super::super) future: Vec<Arc<Spot>>,
   /// The marked songs in the middle.
   pub(in super::super) marked: Marked,
   /// Only the lists on the left with this in their name are shown.
   pub(in super::super) own_query: String,
   /// Whether the text field for that was used last, see `typing`.
   pub(in super::super) is_own_chosen: bool,
   /// Whether there are more than the first few songs of an artist.
   pub(in super::super) shows_all_songs: bool,
   /// What the music comes from, by its link. It's only here if it's not in any other list,
   /// and `None` if Spotify doesn't know it.
   pub(in super::super) source: Option<(String, Option<List>)>,
}

impl Shelf {
   pub(in super::super) fn empty() -> Self {
      Self {
         lists:  Load::Loading,
         albums: None,
         artists: None,
         shows: None,
         kept: HashMap::new(),
         shown: Filter::Playlists,
         on_top: None,
         is_recent_open: false,
         home: Home::default(),
         expanded: None,
         history: Vec::new(),
         has_clicked_result: false,
         played_from: None,
         opened: None,
         order:  Order::default(),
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
         known: Known::default(),
         knows_more: false,
         picker: None,
         menu: None,
         dialog: None,
         new_name: None,
         moved: None,
         devices: None,
         is_moved: false,
         past: Vec::new(),
         future: Vec::new(),
         marked: Marked::default(),
         own_query: String::new(),
         is_own_chosen: false,
         shows_all_songs: false,
         source: None,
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
         Kind::Album | Kind::Artist | Kind::Show | Kind::Radio => false,
      }
   }

   pub(in super::super) fn is_searching(&self) -> bool {
      !self.query.trim().is_empty()
   }

   /// The lists on the left.
   pub(in super::super) fn own(&self) -> &Load<Vec<List>> {
      let other = match self.shown {
         Filter::Albums => &self.albums,
         Filter::Artists => &self.artists,
         Filter::Podcasts => &self.shows,
         _ => return &self.lists,
      };
      other.as_ref().unwrap_or(&Load::Loading)
   }

   /// Lists that are in the middle: search results, or albums of an artist.
   pub(in super::super) fn results(&self) -> Vec<&List> {
      match self.page() {
         Page::Found => self.found.ready().map_or_else(Vec::new, |found| found.lists.iter().collect()),
         Page::Opened => self.sections().iter().flat_map(|section| &section.items).collect(),
         _ => Vec::new(),
      }
   }

   /// The one at this position in them.
   pub(in super::super) fn result(&self, index: u64) -> Option<&List> {
      self.results().get(index as usize).copied()
   }

   /// What the opened artist has made.
   pub(in super::super) fn sections(&self) -> &[Section] {
      self.opened_tracks().filter(|_| self.page() == Page::Opened).map_or(&[], |tracks| &tracks.sections)
   }

   /// The songs that are on the screen right now.
   pub(in super::super) fn tracks(&self) -> &[Track] {
      match self.page() {
         Page::Found => self.found.ready().map_or(&[], |found| &found.tracks),
         Page::Opened => self.opened_tracks().map_or(&[], |tracks| &tracks.items),
         _ => &[],
      }
   }

   /// The ones that are on the screen, and a few more. Long playlists have too many
   /// covers to load all of them.
   fn tracks_in_sight(&self) -> Vec<&Track> {
      let tracks = self.tracks();
      if self.page() != Page::Opened {
         return tracks.iter().collect();
      }
      let rows = scroll::rows_in_sight(scroll::SONGS).unwrap_or(0..PAGE as usize);
      let first = rows.start.saturating_sub(FURTHER);
      let order = self.order().into_iter().skip(first).take(rows.len() + 2 * FURTHER);
      order.map(|index| &tracks[index]).collect()
   }

   pub(super) fn opened_tracks(&self) -> Option<&Tracks> {
      self.opened.as_ref()?.1.ready()
   }

   /// Songs and lists on the home page and in the recent searches.
   fn items(&self) -> Vec<&Item> {
      let is_home = self.page() == Page::Home;
      let recent = self.history.iter().chain(self.home.items(home::Part::Recent));
      let recent = recent.filter(|_| self.shows_recent());
      let at_home = self.home.parts().flat_map(|(.., items)| items).filter(|_| is_home);
      let best = self.found.ready().and_then(|found| found.best.as_ref()).filter(|_| self.is_searching());
      best.into_iter().chain(recent).chain(at_home).collect()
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
      let queue = self.queue.ready().filter(|_| matches!(self.side, Some(Side::Queue | Side::Playing)));
      // Only the next one is there.
      let queued = if self.side == Some(Side::Playing) { 1 } else { usize::MAX };
      let friends = if self.side == Some(Side::Friends) { friends::pictures() } else { Vec::new() };
      let songs = self.tracks_in_sight().into_iter().chain(queue.into_iter().flat_map(Queue::tracks).take(queued));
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
