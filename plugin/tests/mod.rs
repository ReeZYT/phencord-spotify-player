//! Shared helpers, the tests are in the files next to this one.

mod big;
mod effects;
mod marked;
mod pages;
mod playlist;
mod plugin;
mod side;
mod small;
mod state;
mod suggestions;
mod text;
mod view;
mod volume;

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use super::{
   keyboard,
   fields,
   state::{
      NowPlaying,
      Position,
      Repeat,
      Song,
   },
};

/// Start of the test song, in ms since 1970.
const T: u64 = 1_800_000_000_000;

/// The current song is global, so tests that change it can't run in parallel.
/// Also forgets what the last test has chosen or typed into.
pub(super) fn lock() -> MutexGuard<'static, ()> {
   static LOCK: Mutex<()> = Mutex::new(());
   let guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
   fields::type_or_not(false);
   keyboard::choose(None);
   guard
}

/// 3:42 long and at 1:26 when it's [`T`].
fn song() -> Song {
   Song {
      title:       "Late Train Home".to_owned(),
      artist:      "The Paper Lanterns".to_owned(),
      album:       "Maps of Nowhere".to_owned(),
      cover:       Some("/home/me/phencord/cache/cover-1.png".to_owned()),
      lyrics:      None,
      is_playing:  true,
      duration_ms: 222_000,
      position:    Some(Position { ms: 86_000, at: T }),
      speed:       None,
      shuffle:     Some(false),
      is_smart:    false,
      repeat:      Some(Repeat::Off),
      volume:      Some(66),
      can_seek:    true,
      can_control: true,
      is_idle:     false,
      can_move:    false,
      is_elsewhere: false,
      link:        None,
      context:     None,
      device:      None,
      quality:     None,
   }
}

fn paused() -> Song {
   Song {
      is_playing: false,
      ..song()
   }
}

fn playing(song: Song) -> NowPlaying {
   NowPlaying::update(None, song, T)
}
