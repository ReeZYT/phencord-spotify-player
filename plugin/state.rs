//! The current song and the position in it.
//!
//! Spotify only reports the position every now and then, so we keep our own
//! clock running in between. Clicks show up right away, even though Spotify
//! takes a moment to react.

use std::sync::Arc;

use super::lyrics::Lyrics;

/// After a click, ignore what Spotify says about the buttons for this long.
const CLICK_WINS_MS: u64 = 1_500;
const NORMAL_SPEED: u32 = 1_000;
/// For unmuting when we never saw it louder than 0.
const DEFAULT_VOLUME: u8 = 50;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Repeat {
   #[default]
   Off,
   All,
   One,
}

impl Repeat {
   /// Same order as the button in Spotify.
   pub(super) const fn next(self) -> Self {
      match self {
         Self::Off => Self::All,
         Self::All => Self::One,
         Self::One => Self::Off,
      }
   }
}

/// Position in the song and when Spotify reported it (ms since 1970).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Position {
   pub(super) ms: u64,
   pub(super) at: u64,
}

/// What Spotify reports. Things it doesn't support right now are `None` or
/// `false`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Song {
   pub(super) title:       String,
   pub(super) artist:      String,
   pub(super) album:       String,
   /// Path of the cover image.
   pub(super) cover:       Option<String>,
   /// `None` if there are none, or if they are turned off.
   pub(super) lyrics:      Option<Arc<Lyrics>>,
   pub(super) is_playing:  bool,
   pub(super) duration_ms: u64,
   pub(super) position:    Option<Position>,
   /// How fast the position moves in per mille, `None` if that's normal. It's 0
   /// while Spotify still has to load something.
   pub(super) speed:       Option<u32>,
   pub(super) shuffle:     Option<bool>,
   /// Whether songs that aren't in the playlist are mixed in.
   pub(super) is_smart:    bool,
   pub(super) repeat:      Option<Repeat>,
   /// Spotify's own volume in percent.
   pub(super) volume:      Option<u8>,
   pub(super) can_seek:    bool,
   /// Whether the buttons do anything.
   pub(super) can_control: bool,
   /// Not a real song, it only says that nothing is playing.
   pub(super) is_idle:     bool,
   /// Whether it can move to another device.
   pub(super) can_move:    bool,
   /// Doesn't play on this PC.
   pub(super) is_elsewhere: bool,
   /// Like `spotify:track:...`, Windows doesn't know it.
   pub(super) link:        Option<String>,
   /// Link of the playlist or album that it's played from.
   pub(super) context:     Option<String>,
   /// Where it's played, in words.
   pub(super) device:      Option<String>,
   /// Only our own player tells us.
   pub(super) quality:     Option<String>,
}

impl Song {
   fn is_same_song(&self, other: &Self) -> bool {
      (&self.title, &self.artist, &self.album) == (&other.title, &other.artist, &other.album)
   }

   fn switches(&self) -> Switches {
      Switches {
         is_playing: self.is_playing,
         shuffle:    self.shuffle,
         repeat:     self.repeat,
         volume:     self.volume,
      }
   }
}

/// Everything the buttons and the volume slider can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Switches {
   is_playing: bool,
   shuffle:    Option<bool>,
   repeat:     Option<Repeat>,
   volume:     Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Clock {
   ms:          u64,
   /// When it was at `ms`.
   at:          u64,
   is_running:  bool,
   /// In per mille.
   speed:       u32,
   /// Time of the last report from Spotify that went into this clock.
   reported_at: u64,
}

impl Clock {
   const fn read(self, time: u64) -> u64 {
      if self.is_running {
         self.ms + time.saturating_sub(self.at) * self.speed as u64 / NORMAL_SPEED as u64
      } else {
         self.ms
      }
   }

   const fn from_report(position: Position, is_running: bool, speed: u32) -> Self {
      Self {
         ms: position.ms,
         at: position.at,
         is_running,
         speed,
         reported_at: position.at,
      }
   }

   /// Starts or stops it at the current position.
   const fn set_running(self, is_running: bool, time: u64) -> Self {
      Self {
         ms: self.read(time),
         at: time,
         is_running,
         speed: NORMAL_SPEED,
         reported_at: self.reported_at,
      }
   }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct NowPlaying {
   song:    Song,
   clock:   Clock,
   /// What the user just clicked, and until when that wins over Spotify.
   clicked: Option<(Switches, u64)>,
   /// Unmuting goes back to this volume.
   audible: u8,
}

impl NowPlaying {
   /// Combines a new report from Spotify with what we showed before.
   pub(super) fn update(before: Option<&Self>, mut song: Song, time: u64) -> Self {
      let same_song = before.filter(|b| b.song.is_same_song(&song));

      let clicked = same_song.and_then(|b| b.clicked).filter(|&(switches, until)| {
         let is_waiting = time < until && switches != song.switches();
         if is_waiting {
            song.is_playing = switches.is_playing;
            song.shuffle = switches.shuffle;
            song.repeat = switches.repeat;
            song.volume = switches.volume;
         }
         is_waiting
      });

      let is_running = song.is_playing;
      let last_report = before.map_or(0, |b| b.clock.reported_at);
      let new_position = song.position.filter(|position| position.at > last_report);
      let clock = match (new_position, same_song) {
         (Some(position), _) => Clock::from_report(position, is_running, song.speed.unwrap_or(NORMAL_SPEED)),
         (None, Some(b)) if b.clock.is_running == is_running => b.clock,
         (None, Some(b)) => b.clock.set_running(is_running, time),
         // New song, but the position is still from the old one.
         (None, None) => {
            Clock {
               ms: 0,
               at: time,
               is_running,
               speed: NORMAL_SPEED,
               reported_at: last_report,
            }
         },
      };
      let audible = song
         .volume
         // Not while the slider is dragged, or it would be 1% after dragging it to 0.
         .filter(|&volume| volume > 0 && clicked.is_none())
         .unwrap_or_else(|| before.map_or(DEFAULT_VOLUME, |b| b.audible));
      Self {
         song,
         clock,
         clicked,
         audible,
      }
   }

   pub(super) const fn song(&self) -> &Song {
      &self.song
   }

   pub(super) fn position(&self, time: u64) -> u64 {
      let ms = self.clock.read(time);
      match self.song.duration_ms {
         0 => ms,
         duration => ms.min(duration),
      }
   }

   pub(super) const fn is_moving(&self) -> bool {
      self.clock.is_running && self.clock.speed > 0
   }

   /// Whether both look the same apart from the position.
   pub(super) fn looks_like(&self, other: &Self) -> bool {
      let without_position = |song: &Song| {
         Song {
            position: None,
            ..song.clone()
         }
      };
      without_position(&self.song) == without_position(&other.song)
   }

   pub(super) fn seek(&mut self, ms: u64, time: u64) {
      self.clock = Clock {
         ms,
         at: time,
         is_running: self.song.is_playing,
         speed: NORMAL_SPEED,
         reported_at: self.clock.reported_at.max(time),
      };
   }

   pub(super) fn toggle(&mut self, time: u64) {
      self.song.is_playing = !self.song.is_playing;
      self.clock = self.clock.set_running(self.song.is_playing, time);
      self.remember_click(time);
   }

   /// Returns the new state, `None` if Spotify doesn't allow shuffle right now.
   pub(super) fn toggle_shuffle(&mut self, time: u64) -> Option<bool> {
      let on = !self.song.shuffle?;
      self.song.is_smart = false;
      self.song.shuffle = Some(on);
      self.remember_click(time);
      Some(on)
   }

   pub(super) const fn set_smart(&mut self) {
      self.song.is_smart = true;
   }

   /// Returns the new state, `None` if Spotify doesn't allow repeat right now.
   pub(super) fn next_repeat(&mut self, time: u64) -> Option<Repeat> {
      let next = self.song.repeat?.next();
      self.song.repeat = Some(next);
      self.remember_click(time);
      Some(next)
   }

   /// Returns the new volume, `None` if it can't be changed right now.
   pub(super) fn set_volume(&mut self, percent: u8, time: u64) -> Option<u8> {
      self.song.volume?;
      self.song.volume = Some(percent);
      self.remember_click(time);
      Some(percent)
   }

   /// Returns the new volume, `None` if it can't be changed right now.
   pub(super) fn toggle_mute(&mut self, time: u64) -> Option<u8> {
      match self.song.volume? {
         0 => self.set_volume(self.audible, time),
         percent => {
            self.audible = percent;
            self.set_volume(0, time)
         },
      }
   }

   fn remember_click(&mut self, time: u64) {
      self.clicked = Some((self.song.switches(), time + CLICK_WINS_MS));
   }
}
