//! Moves a song of a playlist with the mouse. A row gets a handle at its left while the
//! mouse is on it, and the song goes where that is let go.

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use super::{
   library,
   scroll,
};

/// The position of the song that is held. `None` in it means that it was let go with
/// Escape, but the button of the mouse is still down.
static HELD: Mutex<Option<Option<u64>>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<Option<u64>>> {
   HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The handle was pressed, or the mouse has moved since then.
pub(super) fn start() {
   if lock().is_some() {
      return;
   }
   let row = scroll::hovered(scroll::SONGS);
   let shelf = library::current().filter(library::Shelf::can_arrange);
   let index = shelf.zip(row).filter(|(shelf, row)| *row < shelf.tracks().len()).map(|(_, row)| row as u64);
   *lock() = Some(index);
}

/// The song that is held, and the row that it would go in front of.
pub(super) fn held() -> Option<(u64, Option<usize>)> {
   let index = (*lock())??;
   Some((index, scroll::gap(scroll::SONGS)))
}

/// The button is up again. Next to the songs nothing happens.
pub(super) fn end(is_dropped: bool) {
   let held = held().filter(|_| is_dropped);
   *lock() = None;
   if let Some((index, Some(gap))) = held {
      library::drop_song(index, gap);
   }
}

/// Returns `false` if nothing was held.
pub(super) fn cancel() -> bool {
   lock().as_mut().and_then(Option::take).is_some()
}

/// The big player is closed, so we won't hear about the button.
pub(super) fn forget() {
   *lock() = None;
}
