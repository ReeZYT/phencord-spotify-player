//! Lets the title of the song move if it's too long, like a sign in a train. This
//! is only when and how far, `view::title` is what it looks like.
//!
//! The title is there several times in different sizes. It's faster where it's
//! larger, so that all of them move at the same time.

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

use super::text;

/// It can be read from the start for this long before it moves.
const REST: Duration = Duration::from_secs(4);
/// How far it moves in a second, relative to the size of the font.
const SPEED: f32 = 2.0;
/// The space until the title starts again, also relative to that.
pub(super) const GAP: f32 = 3.0;
/// It isn't on the screen anymore if that many pictures were drawn without it.
const GONE: u8 = 5;

struct Title {
   text:   String,
   since:  Instant,
   /// How many pictures were asked for since it was drawn the last time.
   unseen: u8,
}

static TITLE: Mutex<Option<Title>> = Mutex::new(None);

fn title() -> MutexGuard<'static, Option<Title>> {
   TITLE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How far the title has moved, from 0 to 1. Then it's back at the start. `None` if
/// it fits into `width`, or without animations in Windows' settings.
pub(super) fn progress(text: &str, font_size: f32, width: f32) -> Option<f32> {
   let moves = text::real_width(text, font_size) > width && !prefers_less_motion();
   moves.then(|| draw(text))
}

/// The same for a title that is too long.
fn draw(text: &str) -> f32 {
   let mut title = title();
   let shown = match &mut *title {
      Some(shown) if shown.text == text => shown,
      title => {
         title.insert(Title {
            text:   text.to_owned(),
            since:  Instant::now(),
            unseen: 0,
         })
      },
   };
   shown.unseen = 0;
   moved(shown.since.elapsed(), way(text)).unwrap_or(0.0)
}

/// How long it takes until the title is at the start again.
fn way(text: &str) -> Duration {
   Duration::from_secs_f32((text::real_width(text, 1.0) + GAP) / SPEED)
}

/// `None` while it rests.
fn moved(elapsed: Duration, way: Duration) -> Option<f32> {
   let round = (REST + way).as_secs_f64();
   let moving = elapsed.as_secs_f64() % round - REST.as_secs_f64();
   (moving >= 0.0).then(|| (moving / way.as_secs_f64()) as f32)
}

/// How long nothing has to be drawn for the title, zero while it moves. `None` if
/// there is none that is too long. Has to be called for every picture.
pub(super) fn pause() -> Option<Duration> {
   let mut title = title();
   let shown = title.as_mut().filter(|shown| shown.unseen < GONE)?;
   let (elapsed, way) = (shown.since.elapsed(), way(&shown.text));
   if moved(elapsed, way).is_some() {
      shown.unseen += 1;
      return Some(Duration::ZERO);
   }
   let round = (REST + way).as_secs_f64();
   Some(REST.saturating_sub(Duration::from_secs_f64(elapsed.as_secs_f64() % round)))
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn rests_moves_and_starts_again() {
      let way = Duration::from_secs(10);
      let at = |ms| moved(Duration::from_millis(ms), way);
      assert_eq!([at(0), at(3_999), at(4_000), at(9_000)], [None, None, Some(0.0), Some(0.5)]);
      assert!(at(13_900).unwrap() > 0.98);
      assert_eq!([at(14_000), at(23_000)], [None, Some(0.5)]);
   }

   #[test]
   fn only_draws_while_a_long_title_is_there() {
      let _lock = super::super::tests::lock();
      *title() = None;
      assert_eq!(progress("Late Train Home", 16.0, 204.0), None);
      assert_eq!(pause(), None);
      let long = "The Unbearably Long Name of a Song That Does Not End";
      // Not `progress`, animations can be turned off where the tests run.
      assert_eq!(draw(long), 0.0);
      assert!(pause().is_some_and(|pause| pause > Duration::from_secs(3)));
      let earlier = Instant::now().checked_sub(REST + Duration::from_secs(1)).unwrap();
      title().as_mut().unwrap().since = earlier;
      assert!(draw(long) > 0.0);
      // Now another song is shown, or the player is gone.
      let pauses: Vec<_> = (0..6).map(|_| pause()).collect();
      assert_eq!(pauses, [[Some(Duration::ZERO); 5].as_slice(), &[None]].concat());
      *title() = None;
   }
}
