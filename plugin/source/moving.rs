//! The music goes from one device to another. Nothing plays for a moment then, and
//! Spotify needs a while to say where it is.

use std::sync::atomic::{
   AtomicU64,
   Ordering,
};

use super::{
   now_ms,
   presence,
};

const AT_MOST_MS: u64 = 5_000;

static SINCE: AtomicU64 = AtomicU64::new(0);

/// Shows the old song until the music is there, and asks Spotify for it more often.
pub(in super::super) fn music_moves() {
   SINCE.store(now_ms(), Ordering::Relaxed);
   presence::look_again();
}

pub(super) fn is_moving(time: u64) -> bool {
   time.saturating_sub(SINCE.load(Ordering::Relaxed)) < AT_MOST_MS
}
