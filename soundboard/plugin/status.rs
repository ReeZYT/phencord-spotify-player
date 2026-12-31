//! Whether others can hear the sounds right now.

use std::sync::atomic::{
   AtomicU8,
   Ordering,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))]
pub(super) enum Status {
   /// Discord's voice program isn't there yet, or you're not in a call.
   NoCall,
   Muted,
   Ready,
   /// Discord has changed its voice program, so the mixer leaves it alone.
   UnknownDiscord,
   /// The mixer couldn't get into it.
   Failed,
}

const ALL: [Status; 5] =
   [Status::NoCall, Status::Muted, Status::Ready, Status::UnknownDiscord, Status::Failed];

/// Position in [`ALL`].
static CURRENT: AtomicU8 = AtomicU8::new(0);

pub(super) fn current() -> Status {
   ALL[usize::from(CURRENT.load(Ordering::Relaxed)) % ALL.len()]
}

/// Returns whether it's something new.
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))]
pub(super) fn set(status: Status) -> bool {
   CURRENT.swap(status as u8, Ordering::Relaxed) != status as u8
}
