//! Redraws the lyrics for every word. It's a thread of its own, because `worker`
//! sometimes has to wait for Spotify and the lyrics would stop until then.

use std::{
   ops::RangeInclusive,
   sync::{
      Condvar,
      Mutex,
      MutexGuard,
      PoisonError,
      atomic::{
         AtomicU32,
         AtomicU64,
         Ordering,
      },
   },
   time::Duration,
};

use super::{
   IS_FOLDED,
   library::{
      self,
      Side,
   },
   source::now_ms,
   state::NowPlaying,
   worker,
};

/// Look again after this long if there is no word to wait for.
const WITHOUT_WORDS: Duration = Duration::from_secs(1);

/// Goes up with everything that can move the next word.
static CHANGES: Mutex<u64> = Mutex::new(0);
static WAKE_UP: Condvar = Condvar::new();

/// Lyrics are late if Discord needs this long to draw them. With more than that it's
/// most likely minimized.
const SLOW_MS: RangeInclusive<u64> = 150..=5_000;
/// When we asked Discord to draw the lyrics, 0 if it has done that.
static ASKED_AT: AtomicU64 = AtomicU64::new(0);
/// So that it doesn't fill the log.
static LINES_LEFT: AtomicU32 = AtomicU32::new(20);

fn changes() -> MutexGuard<'static, u64> {
   CHANGES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// It's another song, or another part of it.
pub(super) fn song_changed() {
   *changes() += 1;
   WAKE_UP.notify_all();
}

/// Ends together with the thread of `worker`.
pub(super) fn run(generation: u64) {
   while worker::is_current(generation) {
      if wait() {
         // The oldest one counts if Discord hasn't drawn it yet.
         let _ = ASKED_AT.compare_exchange(0, now_ms(), Ordering::Relaxed, Ordering::Relaxed);
         worker::redraw_lyrics();
      }
   }
}

/// Returns `true` when it's time for the next word.
fn wait() -> bool {
   let seen = *changes();
   let next_word = worker::current()
      .filter(|_| library::shows_lyrics() || !IS_FOLDED.load(Ordering::Relaxed))
      .and_then(|now| until_next_word(&now, now_ms()));
   let result = WAKE_UP
      .wait_timeout_while(changes(), next_word.unwrap_or(WITHOUT_WORDS), |changes| *changes == seen)
      .unwrap_or_else(PoisonError::into_inner)
      .1;
   next_word.is_some() && result.timed_out()
}

/// Has to be called when the lyrics are drawn. Says in the log if Discord needed
/// long for it, because then they are late.
pub(super) fn was_drawn() {
   let asked_at = ASKED_AT.swap(0, Ordering::Relaxed);
   let late = now_ms().saturating_sub(asked_at);
   if asked_at == 0 || !SLOW_MS.contains(&late) {
      return;
   }
   let left = LINES_LEFT.load(Ordering::Relaxed);
   if left > 0 {
      LINES_LEFT.store(left - 1, Ordering::Relaxed);
      log::info!("spotify player: Discord needed {late} ms to draw the lyrics");
   }
}

/// `None` if there's nothing to highlight.
fn until_next_word(now: &NowPlaying, time: u64) -> Option<Duration> {
   let position = now.position(time);
   let lyrics = now
      .song()
      .lyrics
      .as_ref()
      .filter(|_| now.is_moving())?;
   // All lines together are a lot to draw, and only the current one stands out.
   let next = if library::open_side() == Some(Side::Lyrics) {
      lyrics.next_line_at(position)
   } else {
      lyrics.next_change(position)
   }?;
   Some(Duration::from_millis(next - position + 5))
}

#[cfg(test)]
mod tests {
   use std::{
      sync::Arc,
      time::Instant,
   };

   use super::{
      super::{
         lyrics::tests::from_lrc,
         state::{
            Position,
            Song,
         },
      },
      *,
   };

   /// The song is at `ms` right now.
   fn at(ms: u64) -> NowPlaying {
      let time = now_ms();
      let song = Song {
         is_playing: true,
         duration_ms: 60_000,
         position: Some(Position { ms, at: time }),
         lyrics: Some(Arc::new(from_lrc("[00:04.30]One\n[00:30.00]Two"))),
         ..Song::default()
      };
      NowPlaying::update(None, song, time)
   }

   #[test]
   fn knows_when_the_next_word_starts() {
      let now = at(4_100);
      let time = now_ms();
      let left = until_next_word(&now, time).unwrap();
      assert!((100..=205).contains(&(left.as_millis() as u64)), "{left:?}");
      assert!(until_next_word(&now, time + 300).unwrap() > Duration::from_secs(20));
      assert_eq!(until_next_word(&now, time + 40_000), None);
   }

   #[test]
   fn wakes_up_for_words_and_jumps() {
      let _lock = super::super::tests::lock();
      IS_FOLDED.store(false, Ordering::Relaxed);
      worker::set(Some(at(4_100)));
      assert!(wait(), "it's time for the first word");

      // The next one is far away, but then somebody jumps in the song.
      worker::set(Some(at(10_000)));
      let started = Instant::now();
      let jump = std::thread::spawn(|| {
         std::thread::sleep(Duration::from_millis(100));
         worker::change(|now| {
            now.seek(29_900, now_ms());
            Some(())
         });
      });
      assert!(!wait());
      assert!(wait(), "it's time for the second one");
      assert!(started.elapsed() < Duration::from_secs(5));
      jump.join().unwrap();
      worker::set(None);
      assert!(!wait(), "nothing is playing");
   }
}
