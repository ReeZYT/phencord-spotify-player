//! Moves songs to another place in a playlist. It's shown right away, and taken back if
//! Spotify doesn't want that.

use std::time::{
   Duration,
   Instant,
};

use super::{
   Job,
   Kind,
   List,
   Load,
   Shelf,
   Track,
   Tracks,
   edit::explain,
   shared,
   shelf::Notice,
   web::{
      Problem,
      Web,
   },
   worker::change,
};

/// Within this time after moving a song nobody else has changed the playlist.
const JUST_NOW: Duration = Duration::from_secs(30);

impl Tracks {
   /// The number of songs in the playlist, as far as we know.
   pub(super) fn end(&self) -> u64 {
      self.total.unwrap_or_else(|| self.items.last().map_or(0, |track| track.place + 1))
   }

   /// Moves the song at `from` in front of the one at `before`.
   fn arrange(&mut self, from: u64, before: u64) {
      let to = if before > from { before - 1 } else { before };
      for track in &mut self.items {
         track.place = match track.place {
            place if place == from => to,
            place if from < place && place <= to => place - 1,
            place if to <= place && place < from => place + 1,
            place => place,
         };
      }
      self.items.sort_by_key(|track| track.place);
      if let Some(next) = self.next.filter(|&next| to >= next) {
         // It's behind the songs that are loaded now.
         self.items.retain(|track| track.place < to);
         self.next = Some(next - 1);
      }
   }

   /// These songs aren't in the playlist anymore.
   pub(super) fn close_gaps(&mut self, removed: &[u64]) {
      for track in &mut self.items {
         track.place -= removed.iter().filter(|&&place| place < track.place).count() as u64;
      }
   }
}

impl Shelf {
   /// Whether the order on the screen is the one of the playlist, and can be changed.
   pub(in super::super) fn can_arrange(&self) -> bool {
      let is_mine = self.opened.as_ref().is_some_and(|(list, _)| self.can_manage(list));
      is_mine && self.can_sort() && !self.is_ordered()
   }

   /// Where the song is in the playlist, `None` if it can't be moved from there.
   pub(super) fn place_of(&self, index: u64) -> Option<u64> {
      let is_mine = self.opened.as_ref().is_some_and(|(list, _)| list.kind == Kind::Playlist && self.can_change(list));
      let track = self.tracks().get(index as usize).filter(|_| is_mine && self.can_sort() && !self.is_sorted());
      track.map(|track| track.place)
   }

   /// Moves the song at `from` in front of the one at `before`, or to the end.
   pub(super) fn arrange(&mut self, from: u64, before: Option<u64>) -> Option<Job> {
      let (list, Load::Ready(tracks)) = self.opened.as_mut()? else {
         return None;
      };
      let end = tracks.end();
      let before = before.unwrap_or(end).min(end);
      let track = tracks.items.iter().find(|track| track.place == from)?.clone();
      if before == from || before == from + 1 {
         return None;
      }
      tracks.arrange(from, before);
      Some(Job::Move {
         list: list.clone(),
         track,
         before,
         count: end,
      })
   }
}

impl Shelf {
   /// Moves the song back to where it was. Returns `false` if it can't be found.
   fn undo(&mut self, list: &List, track: &Track, before: u64) -> bool {
      let Some((_, Load::Ready(tracks))) = self.opened.as_mut().filter(|(opened, _)| opened == list) else {
         return false;
      };
      let old = track.place;
      let place = if before > old { before - 1 } else { before };
      let is_there = tracks.items.iter().any(|other| other.place == place && other.uri == track.uri);
      if is_there {
         tracks.arrange(place, if place < old { old + 1 } else { old });
      }
      is_there
   }
}

impl Shelf {
   /// Moves all of these in front of the one that is at `before`, they keep their order.
   fn arrange_all(&mut self, mut places: Vec<u64>, before: u64) -> Vec<Job> {
      places.sort_unstable();
      let mut jobs = Vec::new();
      // Every one that comes from above makes a gap for the next one.
      let above = places.iter().filter(|&&place| place < before).zip(0..);
      let above: Vec<_> = above.map(|(place, moved)| (place - moved, before)).collect();
      let below = places.iter().filter(|&&place| place >= before).zip(0..);
      let below: Vec<_> = below.map(|(&place, moved)| (place, before + moved)).collect();
      for (from, before) in above.into_iter().chain(below) {
         jobs.extend(self.arrange(from, Some(before)));
      }
      self.marked.clear();
      jobs
   }

   /// The list in this row on the left if songs can be added to it.
   pub(in super::super) fn takes_songs(&self, row: usize) -> Option<&List> {
      let list = self.own().ready()?.get(*self.own_order().get(row)?)?;
      self.can_change(list).then_some(list)
   }
}

/// Songs were dragged in front of the one at the position `gap` in the middle, or behind
/// all of them.
pub(in super::super) fn drop_songs(indexes: &[u64], gap: usize) {
   let mut shared = shared();
   let Some(shelf) = shared.shelf.as_mut().filter(|shelf| shelf.can_arrange()) else {
      return;
   };
   let places: Vec<_> = indexes.iter().filter_map(|&index| shelf.place_of(index)).collect();
   let below = shelf.tracks().get(gap).map(|track| track.place);
   let Some(before) = below.or_else(|| Some(shelf.tracks().last()?.place + 1)) else {
      return;
   };
   for job in shelf.arrange_all(places, before) {
      shared.add(job);
   }
}

/// Songs were dragged to this row on the left.
pub(in super::super) fn drop_on_list(indexes: &[u64], row: usize) {
   let mut shared = shared();
   let job = shared.shelf.as_ref().and_then(|shelf| {
      let list = shelf.takes_songs(row)?.clone();
      let tracks = shelf.tracks_at(indexes);
      (!tracks.is_empty()).then_some(Job::Add { tracks, list })
   });
   if let Some(job) = job {
      shared.add(job);
   }
}

/// `count` is how many songs we think there are.
pub(super) fn move_song(generation: u64, own: &mut Web, list: &List, track: &Track, before: u64, count: u64) {
   let was_just_moved = {
      let shared = shared();
      let moved = shared.shelf.as_ref().and_then(|shelf| shelf.moved.as_ref());
      moved.is_some_and(|(moved, time)| moved == list && time.elapsed() < JUST_NOW)
   };
   // Spotify only knows positions, so it would move another song.
   let is_there = if was_just_moved { Ok(true) } else { is_there(own, list, track, count) };
   let result = is_there.and_then(|is_there| {
      if is_there { own.move_song(list, track.place, before).map(Some) } else { Ok(None) }
   });
   let has_failed = result.is_err();
   let text = match result {
      Ok(Some(version)) => {
         change(generation, |shelf| {
            shelf.version_changed(list, version);
            shelf.moved = Some((list.clone(), Instant::now()));
         });
         return;
      },
      Ok(None) => "Somebody has changed this playlist, try it again".to_owned(),
      Err(problem) => explain(&problem),
   };
   let mut shared = shared();
   if shared.generation == generation {
      let count = shared.jobs.len();
      shared.jobs.retain(|job| !matches!(job, Job::Move { list: other, .. } if other == list));
      let can_undo = has_failed && count == shared.jobs.len();
      let is_undone = shared.shelf.as_mut().is_some_and(|shelf| can_undo && shelf.undo(list, track, before));
      let opened = shared.shelf.as_ref().filter(|_| !is_undone).and_then(|shelf| shelf.opened.as_ref());
      if let Some(list) = opened.map(|(opened, _)| opened).filter(|opened| *opened == list).cloned() {
         shared.open_list(list);
      }
   }
   drop(shared);
   change(generation, |shelf| {
      shelf.moved = None;
      shelf.notice = Some(Notice::new(text));
   });
}

fn is_there(own: &mut Web, list: &List, track: &Track, count: u64) -> Result<bool, Problem> {
   let there = own.song_at(list, track.place)?;
   let is_same = |other: &Track| other.uri == track.uri || other.saved_as == track.saved_as;
   Ok(there.items.first().is_some_and(is_same) && there.total.is_none_or(|total| total == count))
}
