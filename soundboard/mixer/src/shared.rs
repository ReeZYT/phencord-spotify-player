//! The memory that the soundboard and the mixer share. The soundboard writes the
//! sound into a ring, the mixer takes it out again and puts it into the microphone.
//! Both include this file, so it has to stay the same for both.

use std::sync::atomic::{
   AtomicU32,
   AtomicU64,
   Ordering,
};

/// Discord's microphone always has this rate.
pub const RATE: usize = 48_000;
/// One second.
const SIZE: usize = RATE;
/// A sound that is older than this is from before Discord stopped listening.
const STALE_MS: u64 = 500;

/// What the mixer has done so far, in [`Shared::status`].
pub const STARTING: u32 = 0;
pub const READY: u32 = 1;
/// This version of Discord looks different in there.
pub const UNKNOWN_DISCORD: u32 = 2;
pub const FAILED: u32 = 3;

/// For the log.
pub fn name_of(status: u32) -> &'static str {
   match status {
      STARTING => "it's starting",
      READY => "it's ready",
      UNKNOWN_DISCORD => "it doesn't know this version of Discord",
      _ => "it failed",
   }
}

/// All zeros is a valid start.
#[repr(C)]
pub struct Shared {
   pub status: AtomicU32,
   /// Counts the blocks of the microphone, it only grows in a call.
   pub blocks: AtomicU32,
   /// Whether you were muted in the last block.
   pub muted:  AtomicU32,
   unused:     AtomicU32,
   /// How many samples have ever been written and read.
   written:    AtomicU64,
   read:       AtomicU64,
   written_at: AtomicU64,
   /// `f32` as bits.
   ring:       [AtomicU32; SIZE],
}

impl Shared {
   /// How many samples still wait for the microphone.
   pub fn waiting(&self) -> usize {
      let written = self.written.load(Ordering::Acquire);
      written.saturating_sub(self.read.load(Ordering::Acquire)) as usize
   }

   /// Only the soundboard calls this. What doesn't fit is lost, that only happens
   /// if nobody listens. `now` is Windows' tick count in ms, the same for all programs.
   pub fn write(&self, samples: &[f32], now: u64) {
      let start = self.written.load(Ordering::Relaxed);
      let count = samples.len().min(SIZE - self.waiting().min(SIZE));
      for (index, sample) in (start..).zip(&samples[..count]) {
         self.ring[index as usize % SIZE].store(sample.to_bits(), Ordering::Relaxed);
      }
      self.written_at.store(now, Ordering::Relaxed);
      self.written.store(start + count as u64, Ordering::Release);
   }

   /// Only the mixer calls this. Adds the sound to a block of the microphone and
   /// returns whether there was any.
   pub fn mix_into(&self, block: &mut [f32], channels: usize, is_muted: bool, now: u64) -> bool {
      self.blocks.fetch_add(1, Ordering::Relaxed);
      self.muted.store(is_muted.into(), Ordering::Relaxed);
      let written = self.written.load(Ordering::Acquire);
      let read = self.read.load(Ordering::Relaxed);
      let waiting = written.saturating_sub(read);
      if waiting == 0 || channels == 0 {
         return false;
      }
      if now.saturating_sub(self.written_at.load(Ordering::Relaxed)) > STALE_MS {
         self.read.store(written, Ordering::Release);
         return false;
      }
      let count = (block.len() / channels).min(waiting as usize);
      if !is_muted {
         for (index, frame) in (read..).zip(block.chunks_exact_mut(channels).take(count)) {
            let sound = f32::from_bits(self.ring[index as usize % SIZE].load(Ordering::Relaxed));
            for sample in frame {
               *sample = (*sample + sound).clamp(-1.0, 1.0);
            }
         }
      }
      self.read.store(read + count as u64, Ordering::Release);
      !is_muted
   }
}
