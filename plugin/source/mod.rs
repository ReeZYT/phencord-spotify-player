//! Where the song comes from: Spotify on this PC, or any other device.
//!
//! - `windows` is the Spotify app on this PC. It's instant and works offline, so
//!   it's used whenever something is playing there.
//! - `connect` is every other device, like your phone. It asks Spotify's web API
//!   with the account that is linked to Discord. The volume always comes from
//!   there, Windows only knows its own.
//! - `soloist` (next to this module) plays without the Spotify app. If the music
//!   comes from there nobody else has to be asked.
//! - `moving` is while the music goes from one device to another.
//! - `presence` is the song in your Discord status. It says when to ask Spotify
//!   again, and steps in if Discord doesn't give us access to the account.

mod connect;
mod covers;
mod creators;
mod login;
mod moving;
mod playback;
mod presence;
#[cfg(test)] mod tests;
#[cfg_attr(not(target_os = "windows"), path = "stub.rs")]
mod windows;

use std::{
   sync::{
      Arc,
      Mutex,
      MutexGuard,
      PoisonError,
   },
   time::{
      SystemTime,
      UNIX_EPOCH,
   },
};

use connect::Connect;
pub(super) use connect::agent;
use covers::Covers;
use creators::Creators;
pub(super) use covers::download;
pub(super) use login::{
   Login,
   describe,
   linked_account,
   path_of_account,
   pause_after,
};
pub(super) use moving::music_moves;
pub(super) use playback::{
   artists,
   cover_url,
   text,
};
pub(super) use presence::{
   listening,
   on_event,
};
pub(super) use windows::{
   languages,
   open,
};
use windows::Windows;

use super::{
   account,
   library,
   soloist,
   state::Song,
   worker::{
      Command,
      Wanted,
   },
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
   /// The Spotify app.
   ThisPc,
   /// Our own player, see `soloist`.
   Discord,
   OtherDevice,
}

pub(super) struct Source {
   windows:      Option<Windows>,
   reconnect_at: u64,
   /// Shared with the thread of [`Source::update_volume`].
   connect:      Arc<Mutex<Connect>>,
   /// Volume of Spotify on this PC.
   volume:       Option<u8>,
   /// Title and link of the last song there.
   link:         Option<(String, String)>,
   /// Only for the songs of `soloist`, `connect` could be locked.
   covers:       Covers,
   creators:     Creators,
   agent:        ureq::Agent,
   /// The last status we have seen, see `presence`.
   status:       u64,
   /// Clicks go to where the song came from.
   shown:        Shown,
   /// What was shown before the music moved to another device.
   last:         Option<Song>,
}

impl Source {
   pub(super) fn new() -> Self {
      Self {
         windows:      None,
         reconnect_at: 0,
         connect:      Arc::new(Mutex::new(Connect::new())),
         volume:       None,
         link:         None,
         covers:       Covers::default(),
         creators:     Creators::new(),
         agent:        connect::agent(),
         status:       0,
         shown:        Shown::ThisPc,
         last:         None,
      }
   }

   /// What's playing right now.
   pub(super) fn poll(&mut self, wanted: Wanted) -> Option<Song> {
      let song = self.look(wanted);
      let is_there = song.as_ref().is_some_and(|song| !song.is_idle);
      if !is_there && self.last.is_some() && moving::is_moving(now_ms()) {
         return self.last.clone();
      }
      self.last.clone_from(&song);
      song
   }

   fn look(&mut self, wanted: Wanted) -> Option<Song> {
      let mut playing = match self.poll_discord() {
         Some(mut song) => {
            song.volume = song.volume.filter(|_| wanted.volume);
            Some(song)
         },
         None => self.poll_elsewhere(wanted),
      };
      if let Some(song) = &mut playing {
         song.is_elsewhere = self.shown == Shown::OtherDevice;
         // Nobody would see what plays there otherwise.
         song.can_move = wanted.other_devices;
         match self.shown {
            Shown::ThisPc => song.device = Some("Spotify on this PC".to_owned()),
            Shown::Discord => song.device = Some("Discord on this PC".to_owned()),
            Shown::OtherDevice => {},
         }
         return playing;
      }
      let idle = soloist::idle_song()?;
      self.shown = Shown::Discord;
      Some(idle)
   }

   fn poll_discord(&mut self) -> Option<Song> {
      let live = soloist::playing_here()?;
      let mut song = live.song?;
      song.cover = live
         .cover_url
         .and_then(|url| self.covers.get(&self.agent, url, now_ms()));
      if let Some(link) = song.link.as_ref().filter(|_| song.artist.is_empty()) {
         let known = || presence::artist_of(&song).or_else(|| library::artist_of(&song));
         song.artist = self.creators.get(&self.agent, link, known, now_ms()).unwrap_or_default();
      }
      self.shown = Shown::Discord;
      Some(song)
   }

   /// The Spotify app or any other device.
   fn poll_elsewhere(&mut self, wanted: Wanted) -> Option<Song> {
      let local = self.poll_windows();
      if !wanted.other_devices {
         self.shown = Shown::ThisPc;
         return local;
      }
      let is_playing_here = local.as_ref().is_some_and(|song| song.is_playing);
      let (shown, mut song) = if is_playing_here {
         (Shown::ThisPc, local)
      } else {
         let remote = self.poll_remote(local.as_ref());
         choose(local, remote)
      };
      self.shown = shown;
      if let Some(song) = &mut song {
         // The heart and the plus need the link, even without the volume.
         if shown == Shown::ThisPc && (wanted.volume || account::is_signed_in()) {
            self.update_volume(song);
            song.volume = self.volume;
            let link = self.link.as_ref().filter(|(title, _)| *title == song.title);
            song.link = link.map(|(_, link)| link.clone());
         }
         if !wanted.volume {
            song.volume = None;
         }
      }
      song
   }

   /// Asks Spotify for the volume and the link of the song on a thread of its own,
   /// because the lyrics would stutter if they had to wait for the answer.
   fn update_volume(&mut self, local: &Song) {
      let time = now_ms();
      // It's locked while the thread is still waiting, then the old volume stays.
      let Ok(mut connect) = self.connect.try_lock() else {
         return;
      };
      follow_status(&mut self.status, &mut connect, time);
      self.volume = connect.volume_here(local);
      if let Some(link) = connect.link_here(local) {
         self.link = Some((local.title.clone(), link));
      }
      let is_due = connect.is_due(time);
      drop(connect);
      if is_due {
         let connect = Arc::clone(&self.connect);
         let thread = std::thread::Builder::new()
            .name("phencord-spotify-volume".to_owned())
            .spawn(move || {
               lock(&connect).poll(now_ms());
            });
         if let Err(e) = thread {
            log::warn!("spotify player: could not start the volume thread: {e}");
         }
      }
   }

   fn poll_remote(&mut self, local: Option<&Song>) -> Option<RemoteSong> {
      let time = now_ms();
      let mut connect = lock(&self.connect);
      let status = follow_status(&mut self.status, &mut connect, time);
      let song = connect.poll(time);
      if song.is_some() || connect.has_access() {
         return song;
      }
      let mut song = connect.with_cover(status.playback?, time);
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
      match (self.shown, &self.windows, command) {
         (Shown::Discord, ..) => soloist::run(command),
         (Shown::OtherDevice, ..) | (_, _, Command::Volume(_)) => {
            lock(&self.connect).run(command, now_ms());
         },
         (Shown::ThisPc, Some(windows), _) => {
            if let Err(e) = windows.run(command) {
               log::warn!("spotify player: {command:?} failed: {e}");
            }
         },
         (Shown::ThisPc, None, _) => {},
      }
   }
}

fn lock(connect: &Mutex<Connect>) -> MutexGuard<'_, Connect> {
   connect.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Lets `connect` ask Spotify again if the Discord status has changed. `seen` is
/// the last one we know.
fn follow_status(seen: &mut u64, connect: &mut Connect, time: u64) -> presence::Status {
   let status = presence::current();
   if *seen != status.revision {
      *seen = status.revision;
      connect.poll_now(time);
   }
   status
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
