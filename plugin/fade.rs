//! Fades the big player in and out.

use std::{
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
   time::{
      Duration,
      Instant,
   },
};

use phencord_backdrop::prefers_less_motion;

use super::worker;

const IN: Duration = Duration::from_millis(200);
const OUT: Duration = Duration::from_millis(140);
const FRAME: Duration = Duration::from_millis(12);

#[derive(Clone, Copy)]
struct Fade {
   /// Where it goes, 0 is gone and 1 is completely there.
   to:      f32,
   from:    f32,
   /// `None` when it's done.
   started: Option<Instant>,
}

static FADE: Mutex<Fade> = Mutex::new(Fade {
   to:      0.0,
   from:    0.0,
   started: None,
});

fn fade() -> MutexGuard<'static, Fade> {
   FADE.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Fade {
   const fn length(self) -> Duration {
      if self.to > self.from { IN } else { OUT }
   }

   fn at(self, elapsed: Duration) -> f32 {
      let part = (elapsed.as_secs_f32() / self.length().as_secs_f32()).min(1.0);
      // Starts quickly and slows down at the end.
      let part = 1.0 - (1.0 - part).powi(3);
      self.from + (self.to - self.from) * part
   }

   fn now(self) -> f32 {
      self.started.map_or(self.to, |started| self.at(started.elapsed()))
   }
}

/// How much of the big player is there, from 0 to 1.
pub(super) fn progress() -> f32 {
   fade().now()
}

/// Continues from where it is if it's still moving. Without animations in Windows'
/// settings it's there right away.
pub(super) fn start(is_in: bool) {
   let started = Instant::now();
   let mut fade = fade();
   *fade = Fade {
      to:      if is_in { 1.0 } else { 0.0 },
      from:    fade.now(),
      started: Some(started),
   };
   drop(fade);
   if prefers_less_motion() {
      finish();
      return;
   }
   let thread = std::thread::Builder::new()
      .name("phencord-spotify-fade".to_owned())
      .spawn(move || run(started));
   if thread.is_err() {
      finish();
   }
}

/// Skips the rest of it.
pub(super) fn finish() {
   fade().started = None;
}

/// Draws every step, until it's done or another one has started.
fn run(started: Instant) {
   loop {
      std::thread::sleep(FRAME);
      let mut fade = fade();
      if fade.started != Some(started) {
         return;
      }
      let is_done = started.elapsed() >= fade.length();
      if is_done {
         fade.started = None;
      }
      drop(fade);
      worker::redraw(true);
      if is_done {
         return;
      }
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn moves_smoothly_in_both_directions() {
      let fade = |from, to| {
         Fade {
            to,
            from,
            started: None,
         }
      };
      let steps = |fade: Fade| [0, 50, 100, 200].map(|ms| fade.at(Duration::from_millis(ms)));
      let opening = steps(fade(0.0, 1.0));
      assert!(opening.is_sorted() && opening[0] == 0.0 && opening[3] == 1.0, "{opening:?}");
      // Closed again before it was completely open.
      let closing = steps(fade(0.5, 0.0));
      assert!(closing.iter().rev().is_sorted() && closing[0] == 0.5 && closing[3] == 0.0);
   }
}
