//! The third state of the shuffle button: songs that aren't in the playlist, but
//! fit to it, are mixed in. Spotify calls that Smart Shuffle and only lets its
//! own apps turn it on, so this does the same with the queue.
//!
//! `library::suggest` looks for the songs.

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use super::{
   library,
   source::now_ms,
   state::Song,
   worker,
};

/// One suggestion, then three songs of the playlist.
const EVERY: u32 = 4;
/// Spotify may still report the old state of the shuffle button for this long.
const SETTLING_MS: u64 = 5_000;

struct Mix {
   /// Link of the playlist.
   playlist: String,
   since:    u64,
   /// Title of the current song.
   title:    String,
   /// How many songs have started since the last suggestion.
   songs:    u32,
}

static MIX: Mutex<Option<Mix>> = Mutex::new(None);

fn mix() -> MutexGuard<'static, Option<Mix>> {
   MIX.lock().unwrap_or_else(PoisonError::into_inner)
}

fn playlist_of(song: &Song) -> Option<&String> {
   song.context.as_ref().filter(|link| link.starts_with("spotify:playlist:"))
}

/// Returns `false` if it's already on, or if this only works after something
/// else: shuffle has to be on, and the music has to come from a playlist.
pub(super) fn turn_on() -> bool {
   let playlist = worker::change(|now| {
      let song = now.song();
      if song.shuffle != Some(true) || song.is_smart {
         return None;
      }
      let playlist = playlist_of(song)?.clone();
      *mix() = Some(Mix {
         playlist: playlist.clone(),
         since:    now_ms(),
         title:    song.title.clone(),
         songs:    0,
      });
      now.set_smart();
      Some(playlist)
   });
   let is_on = playlist.is_some();
   if let Some(playlist) = playlist {
      library::suggest(&playlist);
   }
   is_on
}

pub(super) fn turn_off() {
   *mix() = None;
}

/// Has to see every report from Spotify. Asks for the next suggestion when it's
/// time for one.
pub(super) fn follow(song: &mut Song, time: u64) {
   let mut guard = mix();
   let Some(mix) = guard.as_mut().filter(|_| !song.is_idle) else {
      return;
   };
   let is_settling = time < mix.since + SETTLING_MS;
   let is_elsewhere = song.context.is_some() && playlist_of(song).is_none();
   if (song.shuffle != Some(true) || is_elsewhere) && !is_settling {
      *guard = None;
      return;
   }
   song.is_smart = true;
   if let Some(playlist) = playlist_of(song) {
      playlist.clone_into(&mut mix.playlist);
   }
   if mix.title != song.title {
      song.title.clone_into(&mut mix.title);
      mix.songs += 1;
      if mix.songs >= EVERY {
         mix.songs = 0;
         library::suggest(&mix.playlist);
      }
   }
}
