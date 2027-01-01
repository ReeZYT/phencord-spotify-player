//! Moves songs with the mouse. A row gets a handle at its left while the mouse is on it. The
//! songs go where that is let go: to another place in the same playlist, or into one of
//! your playlists on the left. All marked songs come along.

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use super::{
   library,
   scroll,
};

/// What is held right now.
struct Held {
   /// The one with the handle.
   index:       u64,
   /// All of them, in the order they are shown.
   songs:       Vec<u64>,
   /// Whether they can go to another place in the same list.
   can_arrange: bool,
}

/// `None` in it means that they were let go with Escape, but the button of the mouse is
/// still down.
static HELD: Mutex<Option<Option<Held>>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<Option<Held>>> {
   HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The handle was pressed, or the mouse has moved since then.
pub(super) fn start() {
   if lock().is_some() {
      return;
   }
   let row = scroll::hovered(scroll::SONGS);
   let held = library::current().zip(row).and_then(|(shelf, row)| {
      let index = shelf.song_in(row)?;
      let can_arrange = shelf.can_arrange();
      (can_arrange || shelf.can_add()).then(|| {
         Held {
            index,
            songs: shelf.with_marked(index),
            can_arrange,
         }
      })
   });
   *lock() = Some(held);
}

pub(super) fn is_held() -> bool {
   matches!(*lock(), Some(Some(_)))
}

/// The songs that are held, empty if there are none.
pub(super) fn songs() -> Vec<u64> {
   lock().as_ref().and_then(Option::as_ref).map(|held| held.songs.clone()).unwrap_or_default()
}

/// The song with the handle, and the row that it would go in front of.
pub(super) fn held() -> Option<(u64, Option<usize>)> {
   let (index, can_arrange) = lock().as_ref()?.as_ref().map(|held| (held.index, held.can_arrange))?;
   Some((index, scroll::gap(scroll::SONGS).filter(|_| can_arrange)))
}

/// The button is up again. Next to the songs and the lists nothing happens.
pub(super) fn end(is_dropped: bool) {
   let gap = held().and_then(|(_, gap)| gap);
   let songs = songs();
   *lock() = None;
   if !is_dropped || songs.is_empty() {
      return;
   }
   if let Some(row) = scroll::hovered(scroll::LISTS) {
      library::drop_on_list(&songs, row);
   } else if let Some(gap) = gap {
      library::drop_songs(&songs, gap);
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
