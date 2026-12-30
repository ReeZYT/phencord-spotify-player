//! Moves like music without hearing any. Music from your phone never arrives at
//! this PC, so there is nothing to listen to.

use std::f32::consts::TAU;

use super::{
   BANDS,
   Bands,
};

/// 112 beats per minute, that fits most songs well enough.
const BEAT_MS: f32 = 60_000.0 / 112.0;
/// All of the waves below are back at their start after this long.
const REPEATS_MS: u64 = 600_000;

/// `position` in the song in ms. The same position always looks the same.
pub(super) fn bands(position: u64) -> Bands {
   let time = (position % REPEATS_MS) as f32;
   let beat = time / BEAT_MS;
   // Strong at the beat, and then it fades.
   let kick = (-3.5 * beat.fract()).exp();
   let snare = (-4.5 * ((beat + 1.0) / 2.0).fract() * 2.0).exp();
   let seconds = time / 1_000.0;
   std::array::from_fn(|band| {
      let height = band as f32 / (BANDS - 1) as f32;
      // Three slow waves that never quite meet, that looks random.
      let wave = |speed: f32, width: f32| (TAU * (seconds * speed + height * width)).sin();
      let melody = 0.5 + 0.2 * wave(0.37, 2.3) + 0.17 * wave(-0.61, 5.1) + 0.13 * wave(1.3, 9.7);
      let low = kick * (1.0 - height * 3.0).max(0.0);
      let high = snare * 0.45 * (height * 2.0 - 0.5).clamp(0.0, 1.0);
      ((0.72 - 0.32 * height) * melody + 0.55 * low + high).clamp(0.04, 1.0)
   })
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn moves_with_a_beat() {
      let bass = |beats: f32| bands((beats * BEAT_MS) as u64)[0];
      assert!(bass(8.02) > bass(8.9) + 0.2);
      for position in (0..700_000).step_by(1_234) {
         assert!(bands(position).iter().all(|band| (0.0..=1.0).contains(band)));
      }
   }
}
