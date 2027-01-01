//! Plays all of your liked songs. Spotify never told anybody that they have a link like a
//! playlist. Its own apps use one, and it works for most accounts. If it doesn't for this
//! one, we send as many of the songs as possible instead.

use std::{
   sync::atomic::{
      AtomicU8,
      Ordering,
   },
   time::Duration,
};

use super::{
   Job,
   Kind,
   List,
   MAX_SONGS,
   Play,
   Shelf,
   Track,
   job::Liked,
   shared,
   suggester::random,
   web::{
      Problem,
      Web,
   },
};

/// Whether the link works, see [`IT_WORKS`].
static STATE: AtomicU8 = AtomicU8::new(NOBODY_KNOWS);
const NOBODY_KNOWS: u8 = 0;
const IT_WORKS: u8 = 1;
const IT_FAILS: u8 = 2;

/// Spotify says yes to some links and then plays nothing, so look what it does.
const LOOKS: u32 = 5;
/// Not in the tests, they shouldn't take that long.
const PAUSE: Duration = Duration::from_millis(if cfg!(test) { 1 } else { 500 });

#[cfg(test)]
pub(super) fn forget_for_tests() {
   STATE.store(NOBODY_KNOWS, Ordering::Relaxed);
}

impl Play {
   /// The liked songs with the link that Spotify's own apps use, `None` if it's something
   /// else or if that doesn't work.
   pub(super) fn with_link(&self) -> Option<Self> {
      let Liked { list, me, is_one } = self.liked.as_ref()?;
      if me.is_empty() || STATE.load(Ordering::Relaxed) == IT_FAILS {
         return None;
      }
      Some(Self {
         context: Some(format!("spotify:user:{me}:collection")),
         tracks: self.tracks.iter().take(usize::from(*is_one)).cloned().collect(),
         length: if *is_one { 0 } else { list.count.unwrap_or(0) },
         liked: None,
         ..self.clone()
      })
   }
}

/// Whether the liked songs really play after Spotify got their link. Only looks until we
/// know it once.
pub(super) fn has_worked(web: &mut Web, result: &Result<(), Problem>) -> bool {
   match result {
      // The device or the internet is the problem then, and not the link.
      Err(Problem::NoAccess | Problem::PremiumRequired | Problem::TooManyRequests(_)) => return true,
      Err(problem) => {
         log::info!("spotify player: no link for the liked songs: {problem:?}");
         return false;
      },
      Ok(()) if STATE.load(Ordering::Relaxed) == IT_WORKS => return true,
      Ok(()) => {},
   }
   for _ in 0..LOOKS {
      std::thread::sleep(PAUSE);
      let Ok(now) = web.get("/me/player", &[]) else {
         continue;
      };
      let link = now["context"]["uri"].as_str().unwrap_or_default();
      if link.ends_with(":collection") && now["is_playing"] == true {
         STATE.store(IT_WORKS, Ordering::Relaxed);
         return true;
      }
   }
   log::info!("spotify player: Spotify doesn't play the liked songs by their link, sending the songs instead");
   STATE.store(IT_FAILS, Ordering::Relaxed);
   false
}

impl Shelf {
   /// Who the liked songs belong to.
   pub(super) fn owner_of_likes(&self) -> Option<String> {
      self.me.clone().or_else(|| self.profile.as_ref().map(|profile| profile.id.clone()))
   }

   /// Links of all liked songs in any order, as far as we have read them.
   fn known_likes(&self) -> Vec<String> {
      let liked = self.known.lists.get("");
      let links = liked.into_iter().flat_map(|contents| contents.songs.iter());
      links.filter(|(link, saved_as)| link == saved_as).map(|(link, _)| link.clone()).collect()
   }

   /// Any of the liked songs, for when they are shuffled. `first` are the ones that have to
   /// be there.
   pub(super) fn some_likes(&self, first: &[String]) -> Vec<String> {
      let mut others = self.known_likes();
      others.retain(|link| !first.contains(link));
      let mut some = first.to_vec();
      while some.len() < MAX_SONGS && !others.is_empty() {
         some.push(others.swap_remove(random(others.len())));
      }
      some
   }
}

/// What to play if the liked songs are clicked, `track` is the one that starts.
pub(super) fn play_from(shelf: &Shelf, list: &List, track: Option<&Track>, play: Play, is_shuffled: bool) -> Play {
   if list.kind != Kind::Liked || play.context.is_some() {
      return play;
   }
   let mut play = play;
   if is_shuffled {
      let first = if track.is_some() { play.tracks.get(..1).unwrap_or_default() } else { &play.tracks[..] };
      play.tracks = shelf.some_likes(first);
      play.length = if track.is_some() { 0 } else { play.tracks.len() as u64 };
   }
   // In another order than the one in Spotify the link is no help.
   let can_have_link = !shelf.is_sorted() || (is_shuffled && track.is_none());
   play.liked = shelf.owner_of_likes().filter(|_| can_have_link).map(|me| {
      Liked {
         list: list.clone(),
         me,
         is_one: track.is_some(),
      }
   });
   play
}

/// For the button on the left, the songs don't have to be loaded for it.
pub(super) fn play_all(list: &List) -> Job {
   let me = shared().shelf.as_ref().and_then(Shelf::owner_of_likes).unwrap_or_default();
   Job::Play(Play {
      liked: Some(Liked {
         list: list.clone(),
         me,
         is_one: false,
      }),
      ..Play::default()
   })
}
