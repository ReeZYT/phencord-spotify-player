//! Adds up everything that plays, once for the others and once for you.

use std::sync::Arc;

use super::board;

pub(super) struct Playing {
   /// See `files`.
   pub(super) id:        String,
   /// The same sound can play several times at once, all of them share it.
   pub(super) samples:   Arc<Vec<f32>>,
   pub(super) at:        usize,
   /// Of the last sample, 1 is the volume of the file.
   pub(super) gain:      f32,
   /// Others don't hear it.
   pub(super) is_secret: bool,
   pub(super) is_ending: bool,
}

impl Playing {
   pub(super) fn new(id: String, samples: Arc<Vec<f32>>, is_secret: bool) -> Self {
      Self {
         gain: gain_of(board::volume(&id)),
         id,
         samples,
         at: 0,
         is_secret,
         is_ending: false,
      }
   }
}

pub(super) fn gain_of(percent: u16) -> f32 {
   f32::from(percent) / 100.0
}

pub(super) struct Block {
   /// `None` if only you hear what plays. Even silence would open the microphone.
   pub(super) microphone: Option<Vec<f32>>,
   pub(super) speakers:   Vec<f32>,
}

/// The next `count` samples of everything that plays, and removes what has ended. The
/// volume only changes slowly within them, a jump would click. `own_gain` is for your
/// speakers, `None` leaves out everything that the others hear.
pub(super) fn mix(playing: &mut Vec<Playing>, count: usize, own_gain: Option<f32>, gain_of: impl Fn(&str) -> f32) -> Block {
   let others_hear_it = playing.iter().any(|one| !one.is_secret);
   let mut microphone = vec![0.0; count];
   let mut speakers = vec![0.0; count];
   for one in playing.iter_mut() {
      let goal = if one.is_ending { 0.0 } else { gain_of(&one.id) };
      let step = (goal - one.gain) / count.max(1) as f32;
      let for_others = if one.is_secret { 0.0 } else { 1.0 };
      // A secret sound without anybody who hears it makes no sense.
      let for_you = own_gain.unwrap_or(if one.is_secret { 1.0 } else { 0.0 });
      let sums = microphone.iter_mut().zip(&mut speakers);
      for ((microphone, speakers), sample) in sums.zip(&one.samples[one.at..]) {
         one.gain += step;
         *microphone += sample * one.gain * for_others;
         *speakers += sample * one.gain * for_you;
      }
      one.gain = goal;
      one.at = (one.at + count).min(one.samples.len());
   }
   if count > 0 {
      playing.retain(|one| !one.is_ending && one.at < one.samples.len());
   }
   Block {
      microphone: others_hear_it.then_some(microphone),
      speakers,
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn sound(length: usize) -> Playing {
      Playing {
         id:        "horn.mp3".to_owned(),
         samples:   Arc::new(vec![0.5; length]),
         at:        0,
         gain:      1.0,
         is_secret: false,
         is_ending: false,
      }
   }

   #[test]
   fn plays_several_at_once() {
      let mut playing = vec![sound(30), sound(10)];
      let block = mix(&mut playing, 20, None, |_| 1.0);
      let microphone = block.microphone.unwrap();
      assert_eq!((microphone[5], microphone[15]), (1.0, 0.5));
      assert!(block.speakers.iter().all(|sample| *sample == 0.0));
      assert_eq!(playing.len(), 1);
      let block = mix(&mut playing, 20, Some(0.5), |_| 1.0);
      let microphone = block.microphone.unwrap();
      assert_eq!((microphone[5], block.speakers[5], microphone[15]), (0.5, 0.25, 0.0));
      assert!(playing.is_empty());
   }

   #[test]
   fn plays_the_same_sound_on_top_of_itself() {
      let first = sound(30);
      let again = Playing { samples: Arc::clone(&first.samples), ..sound(0) };
      let mut playing = vec![first];
      mix(&mut playing, 10, None, |_| 1.0);
      playing.push(again);
      let block = mix(&mut playing, 30, None, |_| 1.0);
      let microphone = block.microphone.unwrap();
      assert_eq!((microphone[5], microphone[25]), (1.0, 0.5));
      assert!(playing.is_empty());
   }

   #[test]
   fn keeps_secrets() {
      for own_gain in [None, Some(1.0)] {
         let mut playing = vec![Playing { is_secret: true, ..sound(30) }];
         let block = mix(&mut playing, 20, own_gain, |_| 1.0);
         assert_eq!((block.microphone, block.speakers[5]), (None, 0.5));
      }
   }

   #[test]
   fn fades_out_instead_of_clicking() {
      let mut playing = vec![sound(100)];
      playing[0].is_ending = true;
      let block = mix(&mut playing, 10, None, |_| 1.0).microphone.unwrap();
      assert!(block.windows(2).all(|pair| pair[1] < pair[0]));
      assert!(block[9].abs() < 0.001 && playing.is_empty());
   }

   #[test]
   fn has_no_limit_for_the_volume() {
      let mut playing = vec![sound(100)];
      mix(&mut playing, 10, None, |_| 4.0);
      assert_eq!(mix(&mut playing, 10, None, |_| 4.0).microphone.unwrap()[5], 2.0);
   }
}
