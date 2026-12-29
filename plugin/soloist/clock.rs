//! Soloist uses the time of Spotify's servers, and the clock of a PC is often a bit
//! off. Without this the lyrics would be too early or too late by that much.

use std::collections::VecDeque;

use serde_json::{
   Value,
   json,
};

use super::messages::TIME;

/// The clock of the PC can be corrected at any time, so only the last few count.
const REMEMBERED: usize = 8;
/// Worth a line in the log.
const NOTICEABLE_MS: i64 = 100;

#[derive(Default)]
pub(super) struct ServerClock {
   /// The last time that Soloist told us.
   last:        Option<i64>,
   /// How much later it was on this PC when each of the last ones arrived.
   differences: VecDeque<i64>,
   logged:      i64,
}

impl ServerClock {
   /// Changes the time of the `position` in an event to the one of this PC. `now` is
   /// when it arrived, in ms since 1970.
   pub(super) fn translate(&mut self, event: &mut Value, now: u64) {
      let Some(told) = event["position"][TIME].as_i64() else {
         return;
      };
      // Soloist sends every new one right away. The first one can be old, and it
      // repeats the last one when we ask for everything.
      if self.last.is_some_and(|last| told > last) {
         if self.differences.len() == REMEMBERED {
            self.differences.pop_front();
         }
         self.differences.push_back(now as i64 - told);
      }
      self.last = self.last.max(Some(told));
      // The others took longer to arrive.
      let Some(&difference) = self.differences.iter().min() else {
         return;
      };
      if (difference - self.logged).abs() >= NOTICEABLE_MS {
         log::info!("spotify player: this PC's clock is {difference} ms ahead of Spotify's");
         self.logged = difference;
      }
      event["position"][TIME] = json!(told + difference);
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   const T: u64 = 1_800_000_000_000;

   #[test]
   fn a_wrong_clock_doesn_t_matter() {
      for wrong in [-90_000, -180, 0, 180, 90_000] {
         let mut clock = ServerClock::default();
         // `told` is right after `T`, and it arrives `late` ms after that.
         let mut translate = |told: u64, late: i64| {
            let mut event = json!({ "position": { "position_ms": 1, TIME: T + told } });
            clock.translate(&mut event, (T as i64 + told as i64 + late + wrong) as u64);
            event["position"][TIME].as_i64().unwrap() - T as i64 - wrong
         };
         // We don't know better yet.
         assert_eq!(translate(0, 5_000), -wrong);
         assert_eq!(translate(10_000, 40), 10_040);
         assert_eq!(translate(20_000, 3), 20_003);
         assert_eq!(translate(30_000, 60), 30_003);
         // The same one again, much later.
         assert_eq!(translate(30_000, 7_000), 30_003);
      }
   }

   #[test]
   fn notices_when_the_clock_was_corrected() {
      let mut clock = ServerClock::default();
      let mut time_of = |told: u64, now: u64| {
         let mut event = json!({ "position": { TIME: told } });
         clock.translate(&mut event, now);
         event["position"][TIME].as_u64().unwrap()
      };
      for step in 0..5 {
         time_of(T + step, T + step - 180);
      }
      assert_eq!(time_of(T + 10, T + 10 - 180), T + 10 - 180);
      for step in 20..40 {
         time_of(T + step, T + step);
      }
      assert_eq!(time_of(T + 50, T + 50), T + 50);
      let mut other = json!({ "type": "queue_changed" });
      ServerClock::default().translate(&mut other, T);
      assert_eq!(other, json!({ "type": "queue_changed" }));
   }
}
