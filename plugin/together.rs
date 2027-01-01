//! Plays the same as one of your friends, at the same position. A real Jam can
//! only be started in the Spotify app, this comes closest to it.
//!
//! Everybody hears it from their own account, nothing is sent to anyone.

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use super::{
   friends::{
      self,
      Heard,
   },
   language::say_with,
   library,
   source::now_ms,
   state::{
      NowPlaying,
      Song,
   },
   view,
   worker::{
      self,
      Command,
   },
};

/// Spotify needs a while until the new song plays everywhere. If it's still another
/// one after this, somebody has chosen that one.
const PATIENCE_MS: u64 = 20_000;
/// Don't play it again if it's only this much off.
const CLOSE_ENOUGH_MS: u64 = 4_000;

struct Together {
   friend:      u64,
   /// The one we play as well. `None` while the friend has paused.
   heard:       Option<Heard>,
   /// Since when something else is playing here.
   other_since: Option<u64>,
}

static TOGETHER: Mutex<Option<Together>> = Mutex::new(None);

fn shared() -> MutexGuard<'static, Option<Together>> {
   TOGETHER.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The friend that you listen along with.
pub(super) fn friend() -> Option<u64> {
   shared().as_ref().map(|together| together.friend)
}

/// Starts or stops it.
pub(super) fn toggle(id: u64) {
   if friend() == Some(id) {
      stop();
      library::notify("Not listening along anymore");
      return;
   }
   let Some(friend) = friends::find(id).filter(|friend| friend.heard.is_live(now_ms())) else {
      return;
   };
   *shared() = Some(Together {
      friend:      id,
      heard:       None,
      other_since: None,
   });
   library::notify(say_with("Listening along with {}", &friend.name));
   follow();
}

/// The music goes on, but it doesn't change with the friend anymore.
pub(super) fn stop() {
   *shared() = None;
}

/// Whoever chooses the music doesn't want to listen along anymore.
pub(super) const fn is_ended_by(key: u32) -> bool {
   matches!(
      key,
      view::PREVIOUS
         | view::NEXT
         | view::TOGGLE
         | view::SEEK
         | view::LINE
         | view::PLAY_TRACK
         | view::PLAY_SIGN
         | view::PLAY_ALL
         | view::PLAY_FOUND
         | view::PLAY_QUEUED
         | view::PLAY_ITEM
         | view::PLAY_LIST
         | view::PLAY_HEARD
   )
}

/// The status of a friend has changed.
pub(super) fn follow() {
   let mut shared = shared();
   let Some(together) = shared.as_mut() else {
      return;
   };
   let new = friends::find(together.friend).map(|friend| friend.heard).filter(|heard| heard.stopped.is_none());
   let old = std::mem::replace(&mut together.heard, new.clone());
   together.other_since = None;
   drop(shared);
   match new {
      Some(new) if old.as_ref().is_some_and(|old| is_in_step(old, &new)) => {},
      Some(new) => {
         if let Some(link) = &new.song.link {
            library::play_along(link, new.started);
         }
      },
      None if old.is_some() => pause(),
      None => {},
   }
}

fn is_in_step(old: &Heard, new: &Heard) -> bool {
   old.song.link == new.song.link && old.started.abs_diff(new.started) < CLOSE_ENOUGH_MS
}

/// The friend has paused too.
fn pause() {
   let command = worker::change(|now| {
      now.song().is_playing.then(|| {
         now.toggle(now_ms());
         Command::Toggle
      })
   });
   if let Some(command) = command {
      worker::send(command);
   }
}

/// Has to see what plays here all the time. Stops if somebody has chosen something
/// else, for example on their phone.
pub(super) fn check(now: Option<&NowPlaying>, time: u64) {
   let mut shared = shared();
   let Some(together) = shared.as_mut() else {
      return;
   };
   let wanted = together.heard.as_ref().map(|heard| &heard.song);
   let is_other = now.map(NowPlaying::song).zip(wanted).is_some_and(|(song, wanted)| is_other(song, wanted));
   if !is_other {
      together.other_since = None;
      return;
   }
   let since = *together.other_since.get_or_insert(time);
   if time.saturating_sub(since) > PATIENCE_MS {
      *shared = None;
      drop(shared);
      library::notify("Not listening along anymore");
   }
}

/// The link can be another one, Spotify has some songs more than once.
fn is_other(song: &Song, wanted: &Song) -> bool {
   song.is_playing && song.link != wanted.link && song.title != wanted.title
}

#[cfg(test)]
mod tests {
   use super::{
      super::{
         friends::tests::{
            anna_plays,
            forget,
            pause,
            play,
         },
         library::{
            plays_for_tests,
            show_for_tests,
            Shelf,
         },
         tests::lock,
      },
      *,
   };

   fn plays(title: &str) -> NowPlaying {
      let song = Song {
         title: title.to_owned(),
         is_playing: true,
         ..Song::default()
      };
      NowPlaying::update(None, song, now_ms())
   }

   #[test]
   fn plays_what_the_friend_plays() {
      let _lock = lock();
      show_for_tests(Shelf::empty());
      anna_plays("One");
      follow();
      assert_eq!(plays_for_tests(), 0);
      toggle(1);
      assert_eq!((friend(), plays_for_tests()), (Some(1), 1));
      follow();
      assert_eq!(plays_for_tests(), 1, "it's still the same song");

      worker::set(Some(plays("One")));
      assert!(pause(1));
      follow();
      assert!(!worker::current().unwrap().song().is_playing);
      play(1, "Two");
      follow();
      assert_eq!(plays_for_tests(), 1, "only the newest one is interesting");
      assert_eq!(library::last_play_for_tests().as_deref(), Some("spotify:track:Two"));

      toggle(1);
      assert_eq!(friend(), None);
      toggle(2);
      assert_eq!(friend(), None, "this one plays nothing");
      worker::set(None);
      forget();
      library::stop();
   }

   #[test]
   fn ends_if_something_else_was_chosen() {
      let _lock = lock();
      show_for_tests(Shelf::empty());
      anna_plays("One");
      toggle(1);
      let time = now_ms();
      check(Some(&plays("Other")), time);
      check(Some(&plays("One")), time + 15_000);
      check(Some(&plays("Other")), time + 16_000);
      assert_eq!(friend(), Some(1), "Spotify can be slow");
      check(Some(&plays("Other")), time + 40_000);
      assert_eq!(friend(), None);
      forget();
      library::stop();
   }
}
