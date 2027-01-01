//! What a click on a play button starts.

use super::{
   Item,
   Job,
   Kind,
   List,
   MAX_SONGS,
   Origin,
   Play,
   Shelf,
   Track,
   liked,
   page::is_searched,
   player,
   shared,
   suggester::random,
};

impl Play {
   fn all_of(list: &List) -> Option<Self> {
      Some(Self {
         context: Some(list.uri()?),
         tracks:  Vec::new(),
         // Spotify can't start in the middle of an artist, and podcasts are never
         // shuffled.
         length:  list.count.filter(|_| !matches!(list.kind, Kind::Artist | Kind::Show)).unwrap_or(0),
         ..Play::default()
      })
   }

   /// Starts with any of these songs if it's shuffled.
   pub(super) fn any_of(tracks: &[Track]) -> Self {
      Self {
         context: None,
         tracks:  tracks.iter().map(|track| track.uri.clone()).collect(),
         length:  tracks.len() as u64,
         ..Play::default()
      }
   }

   /// Only this song, and then its album. Otherwise the music would stop after it.
   fn song(track: &Track) -> Self {
      Self {
         context: track.album_id.as_ref().map(|id| format!("spotify:album:{id}")),
         tracks:  vec![track.uri.clone()],
         at_ms:   track.resume_ms(),
         ..Self::default()
      }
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

pub(super) fn play_all(list: &List) -> Job {
   Play::all_of(list).map_or_else(|| liked::play_all(list), Job::Play)
}

/// Plays all of one of your lists, `index` is its position on the left.
pub(in super::super) fn play_own(index: u64) {
   let list = {
      let shared = shared();
      let lists = shared.shelf.as_ref().and_then(|shelf| shelf.own().ready());
      lists.and_then(|lists| lists.get(index as usize)).cloned()
   };
   if let Some(list) = list {
      let job = play_all(&list);
      shared().add(job);
   }
}

/// Plays all of a list in the middle, see [`Shelf::results`].
pub(in super::super) fn play_found(index: u64) {
   let mut shared = shared();
   let list = shared.shelf.as_ref().and_then(|shelf| shelf.result(index)).cloned();
   if let Some((list, play)) = list.and_then(|list| Play::all_of(&list).map(|play| (list, play))) {
      shared.remember_result(Item::List(list));
      shared.add(Job::Play(play));
   }
}

/// Opens a list of the home page or the recent searches, or plays the song. For
/// `place` see [`super::place`].
pub(in super::super) fn open_item(place: u64) {
   match clicked(place) {
      Some(Item::List(list)) => shared().open_clicked(list),
      Some(Item::Song(track)) => shared().add(Job::Play(Play::song(&track))),
      Some(Item::Search(_)) | None => {},
   }
}

/// The same, but it also plays lists right away.
pub(in super::super) fn play_item(place: u64) {
   match clicked(place) {
      Some(Item::List(list)) => {
         let job = play_all(&list);
         shared().add(job);
      },
      Some(Item::Song(track)) => shared().add(Job::Play(Play::song(&track))),
      Some(Item::Search(_)) | None => {},
   }
}

/// What is there. If it's one of the recent searches it comes to the top.
fn clicked(place: u64) -> Option<Item> {
   let mut shared = shared();
   let shelf = shared.shelf.as_mut()?;
   let item = shelf.item(place)?.clone();
   if is_searched(place) {
      let job = shelf.remember(item.clone());
      shared.add(job);
   }
   Some(item)
}

/// Plays only the song with this link.
pub(in super::super) fn play_link(link: String) {
   shared().add(Job::Play(Play {
      context: None,
      tracks:  vec![link],
      length:  0,
      ..Play::default()
   }));
}

/// Plays the same song as somebody else, `since` is when theirs has started.
pub(in super::super) fn play_along(link: &str, since: u64) {
   let mut shared = shared();
   shared.jobs.retain(|job| !matches!(job, Job::Play(_)));
   shared.add(Job::Play(Play {
      context: None,
      tracks:  vec![link.to_owned()],
      since:   Some(since),
      ..Play::default()
   }));
   shared.start_thread();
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
      ..Play::default()
   };
   shared.add(Job::Play(play));
}

/// Plays the song at this position, or the whole opened list with `None`.
pub(in super::super) fn play(index: Option<u64>) {
   let is_shuffled = player::current().and_then(|now| now.song().shuffle) == Some(true);
   let mut shared = shared();
   let play = shared.shelf.as_ref().and_then(|shelf| what_to_play(shelf, index, is_shuffled));
   let track = shared.shelf.as_ref().zip(index).and_then(|(shelf, index)| shelf.tracks().get(index as usize));
   if let Some(track) = track.cloned() {
      shared.remember_result(Item::Song(track));
   }
   let opened = shared.shelf.as_ref().filter(|shelf| !shelf.is_searching()).and_then(|shelf| shelf.opened.as_ref());
   let list = opened.map(|(list, _)| list).filter(|list| matches!(list.kind, Kind::Liked | Kind::Playlist | Kind::Radio)).cloned();
   let play = play.map(|play| {
      match shared.shelf.as_ref().zip(list.as_ref()) {
         Some((shelf, list)) => {
            let track = index.and_then(|index| shelf.tracks().get(index as usize));
            liked::play_from(shelf, list, track, play, is_shuffled)
         },
         None => play,
      }
   });
   match (play, list) {
      (Some(play), Some(list)) if play.context.is_none() => shared.play_songs_of(&list, play),
      (Some(play), _) => shared.add(Job::Play(play)),
      (None, _) => {},
   }
}

fn what_to_play(shelf: &Shelf, index: Option<u64>, is_shuffled: bool) -> Option<Play> {
   let opened = shelf.opened.as_ref().filter(|_| !shelf.is_searching());
   // Spotify only knows the order of the playlist. It doesn't matter for shuffle.
   let is_sorted = shelf.is_sorted() && !(index.is_none() && is_shuffled);
   let whole = opened.filter(|_| index.is_none() && !is_sorted);
   if let Some(play) = whole.and_then(|(list, _)| Play::all_of(list)) {
      return Some(play);
   }
   let order = shelf.order();
   let start = match index {
      Some(index) => order.iter().position(|&other| other == index as usize)?,
      None => 0,
   };
   let tracks: Vec<_> = order[start..].iter().map(|&index| &shelf.tracks()[index]).collect();
   let first = *tracks.first()?;
   let at_ms = index.and_then(|_| first.resume_ms());
   let context = if shelf.is_searching() {
      Play::song(first).context
   } else {
      let list = opened.map(|(list, _)| list);
      // Spotify can't start in the middle of an artist.
      list.filter(|list| list.kind != Kind::Artist && !is_sorted).and_then(List::uri)
   };
   let count = match (&context, index) {
      (Some(_), _) => 1,
      (None, _) if is_sorted => MAX_SONGS,
      (None, Some(_)) => MAX_SONGS,
      // All of them, so that any of them can be the first one.
      (None, None) => tracks.len(),
   };
   Some(Play {
      context,
      tracks: tracks.iter().take(count).map(|track| track.uri.clone()).collect(),
      length: if index.is_none() && !is_sorted { count as u64 } else { 0 },
      at_ms,
      ..Play::default()
   })
}
