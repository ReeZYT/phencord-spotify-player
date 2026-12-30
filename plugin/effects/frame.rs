//! What the effects look like at one moment, and how they go on from there.

use std::time::Instant;

use super::{
   BANDS,
   Bands,
   BarStyle,
};

/// It takes this many seconds for the wave to move by one hill.
const WAVE_SECONDS: f32 = 2.4;
/// The same as `times`, but for the height of the wave.
const SWING: [f32; 2] = [0.25, 0.16];
/// Never move further than this at once.
const LONGEST: f32 = 0.1;

/// Everything that moves, all values are from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Frame {
   /// How loud each part of the sound is.
   pub(in super::super) bands: Bands,
   /// How high the wave is, 0 while the song is paused.
   pub(in super::super) swing: f32,
   /// How far the wave has moved, starts again at 0 after one hill.
   pub(in super::super) phase: f32,
}

/// Where everything was at some time, and where it goes from there.
pub(super) struct Moving {
   pub(super) frame:  Frame,
   pub(super) style:  BarStyle,
   /// `None` if the song is paused.
   pub(super) toward: Option<Bands>,
   pub(super) at:     Instant,
}

/// How many seconds a band needs to get most of the way up, and down.
const fn times(style: BarStyle) -> [f32; 2] {
   match style {
      // Only a few large hills, they would look nervous if they were faster.
      BarStyle::Pulse => [0.07, 0.3],
      _ => [0.03, 0.16],
   }
}

impl Moving {
   pub(super) fn now(&self) -> Frame {
      let seconds = self.at.elapsed().as_secs_f32().min(LONGEST);
      self.frame.next(self.style, self.toward.as_ref(), seconds)
   }
}

impl Frame {
   pub(super) const STILL: Self = Self {
      bands: [0.0; BANDS],
      swing: 0.0,
      phase: 0.0,
   };

   /// The frame after this many seconds. `bands` is where it goes, `None` if the song
   /// is paused.
   pub(super) fn next(self, style: BarStyle, bands: Option<&Bands>, seconds: f32) -> Self {
      let toward = |from: f32, to: f32, [up, down]: [f32; 2]| {
         let time = if to > from { up } else { down };
         let value = from + (to - from) * (1.0 - (-seconds / time).exp());
         // It would never get there completely.
         if (value - to).abs() < 0.004 { to } else { value }
      };
      let is_playing = bands.is_some();
      Self {
         bands: std::array::from_fn(|band| {
            let (from, to) = (self.bands[band], bands.map_or(0.0, |bands| bands[band]));
            toward(from, to, times(style))
         }),
         swing: toward(self.swing, f32::from(is_playing), SWING),
         phase: if is_playing { (self.phase + seconds / WAVE_SECONDS).fract() } else { self.phase },
      }
   }

   pub(super) fn is_still(&self) -> bool {
      self.swing == 0.0 && self.bands.iter().all(|&band| band == 0.0)
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   const SECONDS: f32 = 0.033;

   #[test]
   fn rises_faster_than_it_falls() {
      let up = Frame::STILL.next(BarStyle::Spectrum, Some(&[1.0; BANDS]), SECONDS);
      assert!(up.bands[0] > 0.6 && up.swing > 0.1, "{up:?}");
      let full = Frame {
         bands: [1.0; BANDS],
         ..Frame::STILL
      };
      let down = full.next(BarStyle::Spectrum, Some(&[0.0; BANDS]), SECONDS);
      assert!((0.7..0.95).contains(&down.bands[0]), "{down:?}");
   }

   #[test]
   fn two_short_steps_are_one_long_step() {
      let step = |frame: Frame, seconds| frame.next(BarStyle::Pulse, Some(&[0.8; BANDS]), seconds);
      let (two, one) = (step(step(Frame::STILL, 0.01), 0.03), step(Frame::STILL, 0.04));
      assert!((two.bands[0] - one.bands[0]).abs() < 0.001);
      assert!((two.phase - one.phase).abs() < 0.001 && (two.swing - one.swing).abs() < 0.001);
   }

   #[test]
   fn comes_to_rest_when_paused() {
      let mut frame = Frame::STILL;
      for _ in 0..90 {
         frame = frame.next(BarStyle::Pulse, Some(&[1.0; BANDS]), SECONDS);
         assert!((0.0..1.0).contains(&frame.phase));
      }
      assert_eq!((frame.bands[7], frame.swing), (1.0, 1.0));
      let phase = frame.phase;
      let frames = (0..200).take_while(|_| {
         frame = frame.next(BarStyle::Pulse, None, SECONDS);
         !frame.is_still()
      });
      assert!((10..80).contains(&frames.count()));
      assert_eq!(frame.phase, phase, "the wave only gets flat, it doesn't move on");
   }
}
