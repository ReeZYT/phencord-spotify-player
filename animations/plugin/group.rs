//! Things that opened together, like all channels of a server. They come in one after
//! another.

use std::{
   collections::HashMap,
   time::Duration,
};

use super::motion::{
   Feel,
   Look,
   Motion,
};

/// Each row starts this much later than the one before.
const STEP: Duration = Duration::from_millis(12);
/// Even long lists have to be there quickly.
const MAX_STEPS: u32 = 12;

pub(super) fn wait_of(place: usize) -> Duration {
   STEP * u32::try_from(place).unwrap_or(MAX_STEPS).min(MAX_STEPS)
}

#[derive(Debug)]
pub(super) struct Group {
   opened: Duration,
   /// The rows and which place each of them has.
   rows:   HashMap<u64, usize>,
}

impl Group {
   pub(super) fn new(now: Duration) -> Self {
      Self { opened: now, rows: HashMap::new() }
   }

   pub(super) fn age(&self, now: Duration) -> Duration {
      now.saturating_sub(self.opened)
   }

   /// Which place `row` has. New ones are added until the last one stands still, after that
   /// you scrolled to them and they are just there.
   pub(super) fn add(&mut self, row: u64, now: Duration, motion: Motion, feel: Feel) -> Option<usize> {
      if let Some(place) = self.rows.get(&row) {
         return Some(*place);
      }
      motion.after(self.age(now), STEP * MAX_STEPS, feel)?;
      let place = self.rows.len();
      self.rows.insert(row, place);
      Some(place)
   }

   /// How many rows have a higher number, the newest message has the highest.
   pub(super) fn newer_than(&self, row: u64) -> usize {
      self.rows.keys().filter(|other| **other > row).count()
   }

   /// A row that starts after those that Discord draws before it.
   pub(super) fn row(&mut self, row: u64, now: Duration, motion: Motion, feel: Feel) -> Option<Look> {
      let place = self.add(row, now, motion, feel)?;
      motion.after(self.age(now), wait_of(place), feel)
   }

   /// Something that starts right away.
   pub(super) fn whole(&self, now: Duration, motion: Motion, feel: Feel) -> Option<Look> {
      motion.after(self.age(now), Duration::ZERO, feel)
   }
}
