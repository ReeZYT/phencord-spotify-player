use std::sync::atomic::Ordering;

use crate::{
   find::find,
   shared::Shared,
};

fn shared() -> Box<Shared> {
   // SAFETY: it only consists of numbers.
   unsafe { Box::<Shared>::new_zeroed().assume_init() }
}

#[test]
fn adds_the_sound_to_your_voice() {
   let shared = shared();
   shared.write(&[0.5; 600], 1000);
   let mut block = [0.25; 480];
   assert!(shared.mix_into(&mut block, 1, false, 1010));
   assert_eq!(block, [0.75; 480]);
   // The rest of it, and then only your voice.
   let mut block = [0.25; 480];
   assert!(shared.mix_into(&mut block, 1, false, 1020));
   assert_eq!((block[119], block[120]), (0.75, 0.25));
   assert!(!shared.mix_into(&mut block, 1, false, 1030));
   assert_eq!(shared.blocks.load(Ordering::Relaxed), 3);
}

#[test]
fn both_sides_get_the_same() {
   let shared = shared();
   shared.write(&[0.1, 0.2], 0);
   let mut block = [0.0; 960];
   assert!(shared.mix_into(&mut block, 2, false, 0));
   assert_eq!(block[..5], [0.1, 0.1, 0.2, 0.2, 0.0]);
}

#[test]
fn stays_silent_while_you_are_muted() {
   let shared = shared();
   shared.write(&[0.5; 480], 0);
   let mut block = [0.0; 480];
   assert!(!shared.mix_into(&mut block, 1, true, 0));
   assert_eq!(block, [0.0; 480]);
   // It doesn't come later either.
   assert_eq!(shared.waiting(), 0);
}

#[test]
fn forgets_old_sounds() {
   let shared = shared();
   shared.write(&[0.5; 480], 1000);
   let mut block = [0.0; 480];
   assert!(!shared.mix_into(&mut block, 1, false, 9000));
   assert_eq!((block[0], shared.waiting()), (0.0, 0));
}

#[test]
fn never_gets_louder_than_possible() {
   let shared = shared();
   shared.write(&[2.0; 480], 0);
   let mut block = [-0.5; 480];
   assert!(shared.mix_into(&mut block, 1, false, 0));
   assert_eq!(block, [1.0; 480]);
}

#[test]
fn a_full_ring_loses_the_newest() {
   let shared = shared();
   for _ in 0..200 {
      shared.write(&[0.5; 480], 0);
   }
   assert_eq!(shared.waiting(), 48_000);
}

#[test]
fn needs_exactly_one_place() {
   assert_eq!(find(&[0x90; 1000]), None);
}
