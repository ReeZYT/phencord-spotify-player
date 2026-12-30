//! Splits sound into low and high parts, for `listen`.

use std::f32::consts::{
   PI,
   TAU,
};

use super::{
   BANDS,
   Bands,
};

pub(super) const RATE: usize = 48_000;
/// How many samples are looked at together, has to be a power of two.
const WINDOW: usize = 2_048;
/// New bands after this many samples, that's 47 times per second.
const STEP: usize = 1_024;

const LOWEST_HZ: f32 = 45.0;
const HIGHEST_HZ: f32 = 14_000.0;
/// High notes are much quieter than low ones in all music, this much per octave.
const TILT_DB: f32 = 3.5;
/// What is this much quieter than the loudest part can't be seen anymore.
const RANGE_DB: f32 = 42.0;
/// Anything below that is silence.
const SILENCE_DB: f32 = -75.0;
/// So that quiet songs move as much as loud ones, it forgets loud parts slowly.
const FORGET_DB: f32 = 0.06;

pub(super) struct Analyzer {
   /// The newest ones are at the end.
   samples:  Vec<f32>,
   /// Of the last few seconds.
   loudest:  f32,
}

impl Analyzer {
   pub(super) const fn new() -> Self {
      Self {
         samples: Vec::new(),
         loudest: SILENCE_DB,
      }
   }

   /// Takes new samples (mono, -1 to 1). Returns the newest bands, `None` if it's
   /// silent or if there aren't enough samples yet.
   pub(super) fn add(&mut self, samples: impl Iterator<Item = f32>) -> Option<Bands> {
      self.samples.extend(samples);
      let mut bands = None;
      while self.samples.len() >= WINDOW {
         bands = self.look();
         self.samples.drain(..STEP);
      }
      bands
   }

   fn look(&mut self) -> Option<Bands> {
      let levels = levels(&self.samples[..WINDOW]);
      let loudest = levels.iter().copied().fold(SILENCE_DB, f32::max);
      if loudest <= SILENCE_DB {
         return None;
      }
      self.loudest = loudest.max(self.loudest - FORGET_DB);
      let quietest = self.loudest - RANGE_DB;
      Some(levels.map(|level| ((level - quietest) / RANGE_DB).clamp(0.0, 1.0)))
   }
}

/// Where each band begins, in Hz. Every one is wider than the one before, that's how
/// ears work too.
fn start_of(band: usize) -> f32 {
   LOWEST_HZ * (HIGHEST_HZ / LOWEST_HZ).powf(band as f32 / BANDS as f32)
}

/// How loud each band is, in dB.
fn levels(samples: &[f32]) -> Bands {
   let len = samples.len();
   // Fades both ends, a hard cut would sound like a click in all bands.
   let fade = |i: usize| 0.5 - 0.5 * (TAU * i as f32 / len as f32).cos();
   let mut parts: Vec<[f32; 2]> = samples.iter().enumerate().map(|(i, sample)| [sample * fade(i), 0.0]).collect();
   transform(&mut parts);
   let step = RATE as f32 / len as f32;
   std::array::from_fn(|band| {
      let first = (start_of(band) / step).round() as usize;
      let last = (start_of(band + 1) / step).round() as usize;
      let loudest = parts[first..last.max(first + 1)]
         .iter()
         .map(|[re, im]| re.hypot(*im) * 4.0 / len as f32)
         .fold(0.0, f32::max);
      let octaves = (start_of(band) / LOWEST_HZ).log2();
      20.0 * loudest.max(1e-6).log10() + if loudest > 1e-5 { octaves * TILT_DB } else { 0.0 }
   })
}

/// The fast Fourier transform (Cooley and Tukey). Each value has a real and an
/// imaginary part.
fn transform(values: &mut [[f32; 2]]) {
   let len = values.len();
   debug_assert!(len.is_power_of_two());
   let bits = len.trailing_zeros();
   for i in 0..len {
      let j = i.reverse_bits() >> (usize::BITS - bits);
      if i < j {
         values.swap(i, j);
      }
   }
   let mut half = 1;
   while half < len {
      for (k, (sin, cos)) in (0..half).map(|k| (k, (-PI * k as f32 / half as f32).sin_cos())) {
         for start in (k..len).step_by(2 * half) {
            let ([a, b], [re, im]) = (values[start], values[start + half]);
            let (re, im) = (re * cos - im * sin, re * sin + im * cos);
            values[start] = [a + re, b + im];
            values[start + half] = [a - re, b - im];
         }
      }
      half *= 2;
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn tone(hz: f32, volume: f32) -> impl Iterator<Item = f32> {
      (0..4 * WINDOW).map(move |i| volume * (TAU * hz * i as f32 / RATE as f32).sin())
   }

   fn highest(bands: &Bands) -> usize {
      (0..BANDS).max_by(|&a, &b| bands[a].total_cmp(&bands[b])).unwrap()
   }

   #[test]
   fn finds_the_right_band() {
      for hz in [100.0, 440.0, 2_000.0, 9_000.0] {
         let bands = Analyzer::new().add(tone(hz, 0.5)).unwrap();
         let band = highest(&bands);
         let around = start_of(band) * 0.8..start_of(band + 1) * 1.25;
         assert!(around.contains(&hz), "{hz} Hz is in band {band}: {bands:?}");
         // Low bands are so narrow that some of them share the same samples.
         assert!(bands.iter().filter(|&&band| band > 0.5).count() < 8, "{bands:?}");
      }
   }

   #[test]
   fn quiet_music_moves_as_much_as_loud_music() {
      let [loud, quiet] = [0.9, 0.01].map(|volume| Analyzer::new().add(tone(300.0, volume)).unwrap());
      assert!((loud[highest(&loud)] - quiet[highest(&quiet)]).abs() < 0.01);
   }

   #[test]
   fn silence_is_nothing() {
      assert_eq!(Analyzer::new().add(std::iter::repeat_n(0.0, 3 * WINDOW)), None);
      assert_eq!(Analyzer::new().add(tone(300.0, 0.5).take(100)), None);
   }
}
