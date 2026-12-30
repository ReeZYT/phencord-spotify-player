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
   Load,
   Page,
   Shared,
   Side,
   Tracks,
   current,
   queue::Moment,
   shared,
};

/// The text in the search field has changed, or the one in the picker.
pub(in super::super) fn search(query: &str) {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return;
   };
   if let Some(picker) = &mut shelf.picker {
      query.clone_into(&mut picker.query);
      return;
   }
   if shelf.query == query {
      return;
   }
   let is_new = !shelf.is_searching() || shelf.found.ready().is_none();
   let finished = if query.is_empty() { shelf.finish_search() } else { None };
   query.clone_into(&mut shelf.query);
   shelf.has_clicked_result = false;
   if is_new {
      shelf.found = Load::Loading;
   }
   shelf.notice = None;
   shared.jobs.retain(|job| !matches!(job, Job::Search(_)));
   finished.into_iter().for_each(|job| shared.add(job));
   if !query.trim().is_empty() {
      shared.add(Job::Search(query.to_owned()));
   }
   super::wake_up();
}

/// Opens one of your lists, `index` is its position on the left.
pub(in super::super) fn open_own(index: u64) {
   let mut shared = shared();
   let lists = shared.shelf.as_ref().and_then(|shelf| shelf.own().ready());
   if let Some(list) = lists.and_then(|lists| lists.get(index as usize)).cloned() {
      shared.open_clicked(list);
   }
}

/// Opens a list in the middle, see [`Shelf::results`].
pub(in super::super) fn open_found(index: u64) {
   let mut shared = shared();
   let shelf = shared.shelf.as_ref();
   if let Some(list) = shelf.and_then(|shelf| shelf.results().get(index as usize)).cloned() {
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
   let mut shared = shared();
   let opened = shared.shelf.as_ref().and_then(|shelf| shelf.opened.as_ref());
   let Some((list, Load::Ready(Tracks { next: Some(offset), .. }))) = opened else {
      return;
   };
   let job = Job::LoadTracks {
      list:   list.clone(),
      offset: *offset,
   };
   if !shared.jobs.contains(&job) {
      shared.add(job);
   }
}

/// The same, but only if somebody has scrolled down to the end.
pub(in super::super) fn load_more_at_end() {
   if scroll::is_near_end(scroll::SONGS) && current().is_some_and(|shelf| shelf.page() == Page::Opened) {
      load_more();
   }
}

/// Shows other lists on the left, `index` is a position in [`Filter::OWN`].
pub(in super::super) fn filter_own(index: u64) {
   let mut shared = shared();
   let Some((shelf, &filter)) = shared.shelf.as_mut().zip(Filter::OWN.get(index as usize)) else {
      return;
   };
   shelf.shown = filter;
   let (place, kind) = match filter {
      Filter::Albums => (&mut shelf.albums, Kind::Album),
      Filter::Artists => (&mut shelf.artists, Kind::Artist),
      _ => return,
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
   if !shared.is_open || side != Some(Side::Queue) {
      return;
   }
   let moment = Moment::now(song.and_then(|song| song.link.clone().or_else(|| Some(song.title.clone()))));
   if shared.queue_for.as_ref() != Some(&moment) {
      shared.queue_for = Some(moment.clone());
      shared.jobs.retain(|job| !matches!(job, Job::LoadQueue(_)));
      shared.add(Job::LoadQueue(moment));
   }
}
