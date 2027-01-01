//! Clicks and keys that change what is shown.

use super::{
   super::{
      scroll,
      state::Song,
   },
   Filter,
   Item,
   Job,
   Kind,
   List,
   Load,
   Page,
   Shared,
   Shelf,
   Side,
   Tracks,
   current,
   queue::Moment,
   shared,
};

/// Opens one of your lists, `index` is its position on the left.
pub(in super::super) fn open_own(index: u64) {
   let mut shared = shared();
   let lists = shared.shelf.as_ref().and_then(|shelf| shelf.own().ready());
   if let Some(list) = lists.and_then(|lists| lists.get(index as usize)).cloned() {
      shared.open_clicked(list);
   }
}

pub(in super::super) fn open_liked() {
   let mut shared = shared();
   let lists = shared.shelf.as_ref().and_then(|shelf| shelf.lists.ready());
   if let Some(list) = lists.and_then(|lists| lists.iter().find(|list| list.kind == Kind::Liked)).cloned() {
      shared.open_clicked(list);
   }
}

/// Opens a list in the middle, see [`Shelf::results`].
pub(in super::super) fn open_found(index: u64) {
   let mut shared = shared();
   let shelf = shared.shelf.as_ref();
   if let Some(list) = shelf.and_then(|shelf| shelf.result(index)).cloned() {
      shared.remember_result(Item::List(list.clone()));
      shared.open_clicked(list);
   }
}

impl Shared {
   /// Something that the search has found was clicked.
   pub(super) fn remember_result(&mut self, item: Item) {
      let shelf = self.shelf.as_mut().filter(|shelf| shelf.is_searching());
      let job = shelf.map(|shelf| {
         shelf.has_clicked_result = true;
         shelf.remember(item)
      });
      if let Some(job) = job {
         self.add(job);
      }
   }
}

/// Loads the next songs of the opened list.
pub(in super::super) fn load_more() {
   shared().load_more();
}

impl Shared {
   pub(super) fn load_more(&mut self) {
      let opened = self.shelf.as_ref().and_then(|shelf| shelf.opened.as_ref());
      let Some((list, Load::Ready(Tracks { next: Some(offset), .. }))) = opened else {
         return;
      };
      let job = Job::LoadTracks {
         list:   list.clone(),
         offset: *offset,
      };
      if !self.jobs.contains(&job) {
         self.add(job);
      }
   }
}

/// The same, but only if somebody has scrolled down to the end.
pub(in super::super) fn load_more_at_end() {
   if !scroll::is_near_end(scroll::SONGS) {
      return;
   }
   match current() {
      // There are albums below the first songs of an artist.
      Some(shelf) if shelf.page() == Page::Opened && !shelf.hides_songs() => load_more(),
      Some(shelf) if shelf.page() == Page::Found => shared().search_more(),
      _ => {},
   }
}

/// So many songs of an artist are shown until somebody wants to see more.
const FIRST_SONGS: usize = 5;
/// And so many that the search has found.
const FIRST_FOUND: usize = 6;

impl Shelf {
   /// How many of the songs in the middle are shown.
   pub(in super::super) fn songs_shown(&self) -> usize {
      match self.page() {
         Page::Found if self.found_shown == Filter::All => FIRST_FOUND,
         Page::Found if self.found_shown != Filter::Songs => 0,
         _ if self.hides_songs() => FIRST_SONGS,
         _ => usize::MAX,
      }
   }

   /// How many rows are above the first song in the middle.
   pub(in super::super) fn rows_above_songs(&self) -> usize {
      if self.page() != Page::Found {
         return 0;
      }
      // Every part has a heading.
      let has_best = self.found_shown == Filter::All && self.found.ready().is_some_and(|found| found.best.is_some());
      if has_best { 3 } else { 1 }
   }

   /// The song in this row in the middle.
   pub(in super::super) fn song_in(&self, row: usize) -> Option<u64> {
      if !matches!(self.page(), Page::Found | Page::Opened) {
         return None;
      }
      let position = row.checked_sub(self.rows_above_songs()).filter(|&position| position < self.songs_shown())?;
      self.order().get(position).map(|&index| index as u64)
   }

   /// Whether the opened artist has more songs than the ones that are shown.
   pub(in super::super) fn hides_songs(&self) -> bool {
      let is_artist = self.opened.as_ref().is_some_and(|(list, _)| list.kind == Kind::Artist);
      is_artist && !self.shows_all_songs && self.page() == Page::Opened
   }
}

impl Shared {
   /// Loads more of what the search has found. Only while one kind of it is shown, or nobody
   /// would know where that goes.
   fn search_more(&mut self) {
      let Some(shelf) = &self.shelf else {
         return;
      };
      let filter = shelf.found_shown;
      let next = shelf.found.ready().and_then(|found| found.next.iter().find(|(other, _)| *other == filter));
      let Some(&(_, offset)) = next else {
         return;
      };
      let job = Job::SearchMore {
         query: shelf.query.clone(),
         filter,
         offset,
      };
      if !self.jobs.contains(&job) {
         self.add(job);
      }
   }
}

/// Shows all songs of the opened artist, or only the first ones again.
pub(in super::super) fn open_songs() {
   if let Some(shelf) = &mut shared().shelf {
      shelf.shows_all_songs = !shelf.shows_all_songs;
   }
}

/// Shows all albums in this part of the page of an artist, or only the first row again.
pub(in super::super) fn open_section(index: u64) {
   let mut shared = shared();
   let Some((artist, Load::Ready(tracks))) = shared.shelf.as_mut().and_then(|shelf| shelf.opened.as_mut()) else {
      return;
   };
   let Some(section) = tracks.sections.get_mut(index as usize) else {
      return;
   };
   section.is_open = !section.is_open;
   let job = section.next.filter(|_| section.is_open).map(|offset| {
      Job::LoadSection {
         artist: artist.clone(),
         release: section.release,
         offset,
      }
   });
   if let Some(job) = job.filter(|job| !shared.jobs.contains(job)) {
      shared.add(job);
   }
}

/// Opens what the music comes from.
pub(in super::super) fn open_source(song: &Song) {
   let mut shared = shared();
   let list = shared.shelf.as_ref().and_then(|shelf| shelf.source_of(song)).cloned();
   if let Some(list) = list {
      shared.open_clicked(list);
   }
}

impl Shelf {
   /// The playlist, album or artist that the song is played from, if we know its name.
   pub(in super::super) fn source_of(&self, song: &Song) -> Option<&List> {
      let opened = self.opened.iter().map(|(list, _)| list);
      let mine = [Some(&self.lists), self.albums.as_ref(), self.artists.as_ref(), self.shows.as_ref()];
      let mine = mine.into_iter().flatten().filter_map(Load::ready).flatten();
      let at_home = self.home.parts().flat_map(|(.., items)| items).chain(&self.history);
      let at_home = at_home.filter_map(|item| if let Item::List(list) = item { Some(list) } else { None });
      let asked = self.source.iter().filter_map(|(_, list)| list.as_ref());
      mine.chain(opened).chain(at_home).chain(asked).find(|list| self.is_source(list, song))
   }
}

/// Shows other lists on the left, `index` is a position in [`Filter::OWN`].
pub(in super::super) fn filter_own(index: u64) {
   let mut shared = shared();
   let Some((shelf, &filter)) = shared.shelf.as_mut().zip(Filter::OWN.get(index as usize)) else {
      return;
   };
   shelf.shown = filter;
   let Some(kind) = filter.kind_to_load() else {
      return;
   };
   let Some(place) = shelf.mine(kind) else {
      return;
   };
   // The old ones stay there until the new ones are loaded.
   if place.as_ref().is_none_or(|place| place.ready().is_none()) {
      *place = Some(Load::Loading);
   }
   shared.add(Job::LoadMine(kind));
}

/// Shows other search results, `index` is a position in [`Filter::FOUND`].
pub(in super::super) fn filter_found(index: u64) {
   if let Some((shelf, &filter)) = shared().shelf.as_mut().zip(Filter::FOUND.get(index as usize)) {
      shelf.found_shown = filter;
      shelf.marked.clear();
   }
}

/// Opens this on the right, or closes it if it's open. `index` is a position in
/// [`Side::ALL`], any other one only closes it.
pub(in super::super) fn show_side(index: usize) {
   if let Some(shelf) = &mut shared().shelf {
      let side = Side::ALL.get(index).copied();
      shelf.side = side.filter(|_| shelf.side != side);
   }
}

/// Loads what is on the screen again, after something went wrong.
pub(in super::super) fn retry() {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return;
   };
   let query = shelf.query.clone();
   let opened = shelf.opened.as_ref().filter(|(_, tracks)| tracks.ready().is_none());
   shelf.home.load_again();
   if shelf.is_searching() {
      shelf.found = Load::Loading;
      shared.add(Job::Search(query));
   } else if let Some((list, _)) = opened.cloned() {
      shared.open_list(list);
   }
   shared.queue_for = None;
   shared.load_lists();
}

/// Has to see every song that starts, the queue changes with it.
pub(in super::super) fn follow(song: Option<&Song>) {
   let mut shared = shared();
   let side = shared.shelf.as_ref().and_then(|shelf| shelf.side);
   if !shared.is_open || !matches!(side, Some(Side::Queue | Side::Playing)) {
      return;
   }
   if let Some(link) = song.and_then(|song| shared.unknown_source(song)) {
      shared.add(Job::LoadSource(link));
   }
   let moment = Moment::now(song.and_then(|song| song.link.clone().or_else(|| Some(song.title.clone()))));
   if shared.queue_for.as_ref() != Some(&moment) {
      shared.queue_for = Some(moment.clone());
      shared.jobs.retain(|job| !matches!(job, Job::LoadQueue(_)));
      shared.add(Job::LoadQueue(moment));
   }
}

impl Shared {
   /// The link that the song is played from, if we have to ask Spotify what that is.
   fn unknown_source(&self, song: &Song) -> Option<String> {
      let shelf = self.shelf.as_ref()?;
      let link = song.context.as_ref().filter(|link| !link.ends_with(":collection"))?;
      let is_asked = shelf.source.as_ref().is_some_and(|(asked, _)| asked == link);
      let job = Job::LoadSource(link.clone());
      (!is_asked && shelf.source_of(song).is_none() && !self.jobs.contains(&job)).then(|| link.clone())
   }
}
