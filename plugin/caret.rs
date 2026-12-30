//! The line that blinks in the search field.

use std::{
   sync::{
      Mutex,
      PoisonError,
      atomic::{
         AtomicBool,
         Ordering,
      },
   },
   time::{
      Duration,
      Instant,
   },
};

use super::{
   fields,
   overlay,
   worker,
};

/// The same as in Windows.
const HALF: Duration = Duration::from_millis(530);

/// It starts to blink from here, `None` if nobody has typed yet.
static SINCE: Mutex<Option<Instant>> = Mutex::new(None);
static IS_RUNNING: AtomicBool = AtomicBool::new(false);

fn elapsed() -> Duration {
   let since = *SINCE.lock().unwrap_or_else(PoisonError::into_inner);
   since.map_or(Duration::ZERO, |since| since.elapsed())
}

const fn is_visible_after(elapsed: Duration) -> bool {
   (elapsed.as_millis() / HALF.as_millis()).is_multiple_of(2)
}

pub(super) fn is_visible() -> bool {
   is_visible_after(elapsed())
}

/// Somebody clicked into the field or typed something, it stays visible for a
/// moment then.
pub(super) fn show() {
   *SINCE.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
   if cfg!(test) || IS_RUNNING.swap(true, Ordering::AcqRel) {
      return;
   }
   let thread = std::thread::Builder::new()
      .name("phencord-spotify-caret".to_owned())
      .spawn(run);
   if let Err(e) = thread {
      // It just doesn't blink then.
      log::warn!("spotify player: could not start the thread for the caret: {e}");
      IS_RUNNING.store(false, Ordering::Release);
   }
}

/// Redraws the field twice per second, as long as somebody can type there.
fn run() {
   while overlay::takes_keys() && fields::is_typing() {
      std::thread::sleep(until_next(elapsed()));
      worker::redraw(true);
   }
   // Phencord doesn't tell us about a click next to the field.
   if !fields::is_typing() {
      fields::leave_name();
      worker::redraw(true);
   }
   IS_RUNNING.store(false, Ordering::Release);
}

fn until_next(elapsed: Duration) -> Duration {
   let part = Duration::from_millis((elapsed.as_millis() % HALF.as_millis()) as u64);
   HALF - part + Duration::from_millis(5)
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn blinks() {
      let at = |ms| is_visible_after(Duration::from_millis(ms));
      assert!(at(0) && at(500) && !at(540) && !at(1_050) && at(1_070));
      let left = until_next(Duration::from_millis(1_000));
      assert_eq!(left, Duration::from_millis(65));
   }
}
