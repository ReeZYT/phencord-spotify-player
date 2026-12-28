//! Where the song comes from: Spotify on this PC, or any other device.
//!
//! - `windows` is the Spotify app on this PC. It's instant and works offline, so
//!   it's used whenever something is playing there.
//! - `connect` is every other device, like your phone. It asks Spotify's web API
//!   with the account that is linked to Discord.
//! - `presence` is the song in your Discord status. It says when to ask Spotify
//!   again, and steps in if Discord doesn't give us access to the account.

mod connect;
mod covers;
mod login;
mod playback;
mod presence;
#[cfg_attr(not(target_os = "windows"), path = "stub.rs")]
mod windows;

use std::time::{
   SystemTime,
   UNIX_EPOCH,
};

use connect::Connect;
pub(super) use presence::on_event;
pub(super) use windows::open_spotify;
use windows::Windows;

use super::{
   state::Song,
   worker::Command,
};

/// How long to wait if Windows doesn't let us see the media sessions at all.
const RECONNECT_MS: u64 = 30_000;

pub(super) fn now_ms() -> u64 {
   SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |d| d.as_millis() as u64)
}

/// A song from another device.
#[derive(Clone, Debug, PartialEq, Eq)]
struct RemoteSong {
   song:       Song,
   /// Spotify on this PC counts as a device too.
   is_this_pc: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
   ThisPc,
   OtherDevice,
}

pub(super) struct Source {
   windows:      Option<Windows>,
   reconnect_at: u64,
   connect:      Connect,
   /// The last status we have seen, see `presence`.
   status:       u64,
   /// Clicks go to where the song came from.
   shown:        Shown,
}

impl Source {
   pub(super) fn new() -> Self {
      Self {
         windows:      None,
         reconnect_at: 0,
         connect:      Connect::new(),
         status:       0,
         shown:        Shown::ThisPc,
      }
   }

   /// What's playing right now. `other_devices` is the setting of the user.
   pub(super) fn poll(&mut self, other_devices: bool) -> Option<Song> {
      let local = self.poll_windows();
      if !other_devices || local.as_ref().is_some_and(|song| song.is_playing) {
         self.shown = Shown::ThisPc;
         return local;
      }
      let remote = self.poll_remote(local.as_ref());
      let (shown, song) = choose(local, remote);
      self.shown = shown;
      song
   }

   fn poll_remote(&mut self, local: Option<&Song>) -> Option<RemoteSong> {
      let time = now_ms();
      let status = presence::current();
      if self.status != status.revision {
         self.status = status.revision;
         self.connect.poll_now(time);
      }
      let song = self.connect.poll(time);
      if song.is_some() || self.connect.has_access() {
         return song;
      }
      let mut song = self.connect.with_cover(status.playback?, time);
      // The status doesn't say which device it is.
      song.is_this_pc = local.is_some_and(|local| local.title == song.song.title);
      Some(song)
   }

   fn poll_windows(&mut self) -> Option<Song> {
      if self.windows.is_none() && now_ms() >= self.reconnect_at {
         self.windows = Windows::connect()
            .inspect_err(|e| log::warn!("spotify player: no access to the media sessions: {e}"))
            .ok();
         self.reconnect_at = now_ms() + RECONNECT_MS;
      }
      let windows = self.windows.as_mut()?;
      windows.poll().unwrap_or_else(|e| {
         // Happens when Spotify was just closed, so connect again next time.
         log::info!("spotify player: no answer: {e}");
         self.windows = None;
         self.reconnect_at = 0;
         None
      })
   }

   pub(super) fn run(&mut self, command: Command) {
      match (self.shown, &self.windows) {
         (Shown::OtherDevice, _) => self.connect.run(command, now_ms()),
         (Shown::ThisPc, Some(windows)) => {
            if let Err(e) = windows.run(command) {
               log::warn!("spotify player: {command:?} failed: {e}");
            }
         },
         (Shown::ThisPc, None) => {},
      }
   }
}

/// Decides what to show when nothing is playing on this PC.
fn choose(local: Option<Song>, remote: Option<RemoteSong>) -> (Shown, Option<Song>) {
   let is_remote_better = |remote: &RemoteSong| {
      match &local {
         // Only paused here, so something that plays elsewhere is more interesting.
         Some(_) => remote.song.is_playing && !remote.is_this_pc,
         // Spotify was closed on this PC, but the web API still remembers it.
         None => remote.song.is_playing || !remote.is_this_pc,
      }
   };
   match remote.filter(is_remote_better) {
      Some(remote) => (Shown::OtherDevice, Some(remote.song)),
      None => (Shown::ThisPc, local),
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn local(is_playing: bool) -> Song {
      Song {
         title: "here".to_owned(),
         is_playing,
         ..Song::default()
      }
   }

   fn remote(is_playing: bool, is_this_pc: bool) -> RemoteSong {
      let song = Song {
         title: "there".to_owned(),
         is_playing,
         ..Song::default()
      };
      RemoteSong { song, is_this_pc }
   }

   #[test]
   fn other_devices_only_win_while_nothing_plays_here() {
      let title = |local, remote| choose(local, remote).1.map(|song| song.title);
      assert_eq!(title(None, None), None);
      assert_eq!(title(None, Some(remote(false, false))).as_deref(), Some("there"));
      assert_eq!(title(Some(local(false)), None).as_deref(), Some("here"));
      assert_eq!(title(Some(local(false)), Some(remote(true, false))).as_deref(), Some("there"));
      assert_eq!(title(Some(local(false)), Some(remote(false, false))).as_deref(), Some("here"));
      // Just paused here, but the web API doesn't know that yet.
      assert_eq!(title(Some(local(false)), Some(remote(true, true))).as_deref(), Some("here"));
      // Just closed here.
      assert_eq!(title(None, Some(remote(false, true))), None);
      // The media keys can be turned off in Spotify, then Windows knows nothing.
      assert_eq!(title(None, Some(remote(true, true))).as_deref(), Some("there"));
   }
}
