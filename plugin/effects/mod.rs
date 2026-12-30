//! The effects for the bar of the song: how it moves, but not how it looks. That's
//! in `view::effects`.
//!
//! - `shapes` paints the curved lines, because Discord can only draw boxes for us
//! - `listen` hears what Spotify plays on this PC, `spectrum` splits it into bands
//! - `pretend` makes something up when there is nothing to hear, for example when
//!   the music comes from your phone
//! - `frame` is what everything looks like at one moment, and how it goes on
//! - this file asks Discord to draw the next frame, also for `marquee`

#[cfg(all(target_os = "windows", not(test)))] mod listen;
mod frame;
mod pretend;
pub(crate) mod shapes;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))] mod spectrum;

use std::{
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
      atomic::{
         AtomicU64,
         Ordering,
      },
   },
   thread::sleep,
   time::{
      Duration,
      Instant,
   },
};

pub(super) use frame::Frame;
use frame::Moving;
use phencord_backdrop::prefers_less_motion;

use super::{
   library,
   marquee,
   preferences,
   source::now_ms,
   worker,
};

/// How many parts the sound is split into, from low to high.
pub(super) const BANDS: usize = 48;
pub(super) type Bands = [f32; BANDS];

/// What the bar of the song looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BarStyle {
   /// A straight line.
   Normal,
   /// A moving wave up to the current position, like in Android.
   Wave,
   /// A line with hills that rise with the music.
   Pulse,
   /// Colorful bars, one for every part of the sound.
   Spectrum,
}

impl BarStyle {
   /// In the order of their buttons.
   pub(super) const ALL: [Self; 4] = [Self::Normal, Self::Wave, Self::Pulse, Self::Spectrum];

   pub(super) const fn code(self) -> &'static str {
      match self {
         Self::Normal => "normal",
         Self::Wave => "wave",
         Self::Pulse => "pulse",
         Self::Spectrum => "spectrum",
      }
   }

   /// Whether it moves with the sound. Nobody listens for the other ones.
   const fn needs_sound(self) -> bool {
      matches!(self, Self::Pulse | Self::Spectrum)
   }
}

const FRAME: Duration = Duration::from_millis(33);
/// Look again after this long if there is nothing to move.
const WHILE_STILL: Duration = Duration::from_millis(300);
/// Discord doesn't draw while it's minimized, so don't ask it all the time.
const NOT_DRAWN: Duration = Duration::from_secs(1);
/// If it was quiet for this long there is probably nothing to hear on this PC.
const QUIET: Duration = Duration::from_millis(1_500);

static CURRENT: Mutex<Option<Moving>> = Mutex::new(None);
/// How often Discord has drawn one of the players.
static DRAWN: AtomicU64 = AtomicU64::new(0);
static HEARD: Mutex<Option<Heard>> = Mutex::new(None);

struct Heard {
   bands: Bands,
   at:    Instant,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
   mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What to draw right now. Discord doesn't always need the same time until it draws,
/// that's why this looks at the clock again.
pub(super) fn frame(is_playing: bool) -> Frame {
   if !prefers_less_motion() {
      return lock(&CURRENT).as_ref().map_or(Frame::STILL, Moving::now);
   }
   // The same picture all the time, for people who turned off animations in Windows.
   Frame {
      bands: if is_playing { pretend::bands(0) } else { [0.0; BANDS] },
      swing: f32::from(is_playing),
      ..Frame::STILL
   }
}

/// Discord is drawing one of the players right now.
pub(super) fn was_drawn() {
   DRAWN.fetch_add(1, Ordering::Relaxed);
}

/// `listen` has heard something.
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))]
fn hear(bands: Bands) {
   *lock(&HEARD) = Some(Heard {
      bands,
      at: Instant::now(),
   });
}

/// Where the bands go while the song plays. `started` is when that began.
fn target(position: u64, started: Instant) -> Bands {
   if let Some(heard) = lock(&HEARD).as_ref().filter(|heard| heard.at.elapsed() < QUIET) {
      return heard.bands;
   }
   if started.elapsed() < QUIET { [0.0; BANDS] } else { pretend::bands(position) }
}

/// Moves the bar as long as somebody can see it. Ends together with the thread of
/// `worker`.
#[cfg_attr(test, allow(dead_code))]
pub(super) fn run(generation: u64) {
   // When the song started to play, `None` while it doesn't.
   let mut started = None;
   #[cfg(all(target_os = "windows", not(test)))]
   let mut listener = None;
   while worker::is_current(generation) {
      let preferences = preferences::current();
      let style = preferences.bar;
      let can_be_seen = library::is_open() || !preferences.is_folded;
      let song = worker::current()
         .filter(|now| style != BarStyle::Normal && can_be_seen && now.song().duration_ms > 0)
         .filter(|_| !prefers_less_motion());
      let position = song.filter(|now| now.song().is_playing).map(|now| now.position(now_ms()));
      #[cfg(all(target_os = "windows", not(test)))]
      if position.is_none() || !style.needs_sound() {
         listener = None;
      } else if listener.is_none() {
         listener = listen::start();
      }
      let frame = lock(&CURRENT).as_ref().map_or(Frame::STILL, Moving::now);
      if position.is_none() && frame.is_still() {
         started = None;
         match marquee::pause() {
            Some(Duration::ZERO) => draw(generation),
            pause => sleep(pause.unwrap_or(WHILE_STILL).min(WHILE_STILL)),
         }
         continue;
      }
      let toward = position.map(|position| {
         let started = *started.get_or_insert_with(Instant::now);
         if style.needs_sound() { target(position, started) } else { [0.0; BANDS] }
      });
      if toward.is_none() {
         started = None;
      }
      *lock(&CURRENT) = Some(Moving {
         frame,
         style,
         toward,
         at: Instant::now(),
      });
      draw(generation);
   }
   *lock(&CURRENT) = None;
}

/// Waits until Discord has really drawn it, so that a slow PC gets fewer frames
/// instead of more and more work.
#[cfg_attr(test, allow(dead_code))]
fn draw(generation: u64) {
   let (drawn, asked) = (DRAWN.load(Ordering::Relaxed), Instant::now());
   worker::redraw_bar();
   sleep(FRAME);
   while DRAWN.load(Ordering::Relaxed) == drawn && asked.elapsed() < NOT_DRAWN && worker::is_current(generation) {
      sleep(Duration::from_millis(10));
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn pretends_only_if_there_is_nothing_to_hear() {
      let long_ago = Instant::now().checked_sub(2 * QUIET).unwrap();
      assert_eq!(target(5_000, Instant::now()), [0.0; BANDS]);
      assert_eq!(target(5_000, long_ago), pretend::bands(5_000));
      hear([0.5; BANDS]);
      assert_eq!(target(5_000, long_ago), [0.5; BANDS]);
      *lock(&HEARD) = None;
   }
}
