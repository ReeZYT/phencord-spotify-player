//! What a click on a play button starts.

use super::{
   Job,
   Kind,
   List,
   Origin,
   PAGE,
   Play,
   Shelf,
   shared,
   suggester::random,
};

impl Play {
   fn all_of(list: &List) -> Option<Self> {
      Some(Self {
         context: Some(list.uri()?),
         tracks:  Vec::new(),
         // Spotify can't start in the middle of an artist.
         length:  list.count.filter(|_| list.kind != Kind::Artist).unwrap_or(0),
         start:   None,
      })
   }

   /// Starts with any of the songs. If Spotify chooses the first one, it's always
   /// one of the same few.
   pub(super) fn shuffle(&mut self) {
      if self.length == 0 {
         return;
      }
      if self.context.is_some() {
         self.start = Some(random(self.length as usize) as u64);
      } else {
         for end in (1..=self.tracks.len()).rev() {
            self.tracks.swap(end - 1, random(end));
         }
      }
   }
}

/// Plays all of one of your lists, `index` is its position on the left.
pub(in super::super) fn play_own(index: u64) {
   let mut shared = shared();
   let lists = shared.shelf.as_ref().and_then(|shelf| shelf.own().ready());
   let Some(list) = lists.and_then(|lists| lists.get(index as usize)) else {
      return;
   };
   if let Some(play) = Play::all_of(list) {
      shared.add(Job::Play(play));
   } else {
      // The liked songs have no link, so this needs the songs themselves.
      drop(shared);
      play(None);
   }
}

/// Plays all of a list in the middle, see [`Shelf::results`].
pub(in super::super) fn play_found(index: u64) {
   let mut shared = shared();
   let list = shared.shelf.as_ref().and_then(|shelf| shelf.results().get(index as usize));
   if let Some(play) = list.and_then(Play::all_of) {
      shared.add(Job::Play(play));
   }
}

/// Plays a song of the queue. `context` is what the music comes from, so that it
/// goes on with that.
pub(in super::super) fn play_queued(index: u64, context: Option<String>) {
   let mut shared = shared();
   let Some(shelf) = &shared.shelf else {
      return;
   };
   let upcoming = shelf.queue.ready().map_or(0, |queue| queue.upcoming.len());
   let Some(track) = shelf.queued(index) else {
      return;
   };
   // Only the songs from the list are in there for sure.
   let is_from_list = (index as usize) < upcoming
      && shelf.queue.ready().is_some_and(|queue| queue.upcoming[index as usize].0 == Origin::List);
   let play = Play {
      context: context.filter(|link| is_from_list && !link.starts_with("spotify:artist:")),
      tracks:  vec![track.uri.clone()],
      length:  0,
      start:   None,
   };
   shared.add(Job::Play(play));
}

/// Plays the song at this position, or the whole opened list with `None`.
pub(in super::super) fn play(index: Option<u64>) {
   let mut shared = shared();
   let play = shared.shelf.as_ref().and_then(|shelf| what_to_play(shelf, index));
   if let Some(play) = play {
      shared.add(Job::Play(play));
   }
}

fn what_to_play(shelf: &Shelf, index: Option<u64>) -> Option<Play> {
   let opened = shelf.opened.as_ref().filter(|_| !shelf.is_searching());
   if let Some(play) = opened.filter(|_| index.is_none()).and_then(|(list, _)| Play::all_of(list)) {
      return Some(play);
   }
   let tracks = shelf.tracks().get(index.unwrap_or(0) as usize..)?;
   let first = tracks.first()?;
   let context = if shelf.is_searching() {
      // Otherwise the music would stop after this song.
      first.album_id.as_ref().map(|id| format!("spotify:album:{id}"))
   } else {
      let list = opened.map(|(list, _)| list);
      // Spotify can't start in the middle of an artist.
      list.filter(|list| list.kind != Kind::Artist).and_then(List::uri)
   };
   let count = match (&context, index) {
      (Some(_), _) => 1,
      (None, Some(_)) => PAGE as usize,
      // All of them, so that any of them can be the first one.
      (None, None) => tracks.len(),
   };
   Some(Play {
      context,
      tracks: tracks.iter().take(count).map(|track| track.uri.clone()).collect(),
      length: if index.is_none() { count as u64 } else { 0 },
      start: None,
   })
}
