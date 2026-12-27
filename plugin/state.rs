//! What Spotify plays, and where in the song it is.
//!
//! Spotify says only now and then where it is, so between that a clock of our
//! own runs. A click shows at once, although Spotify needs a moment for it.

/// How long a click counts for more than what Spotify says.
const HOLD_MS: u64 = 1_500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Repeat {
   #[default]
   Off,
   All,
   One,
}

impl Repeat {
   /// In the order of Spotify's own button.
   pub(super) const fn next(self) -> Self {
      match self {
         Self::Off => Self::All,
         Self::All => Self::One,
         Self::One => Self::Off,
      }
   }
}

/// The place in the song, and when Spotify said so. Times are in milliseconds
/// since 1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Place {
   pub(super) ms: u64,
   pub(super) at: u64,
}

/// One look at Spotify. What it does not offer is `None` or `false`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Report {
   pub(super) title:       String,
   pub(super) artist:      String,
   pub(super) album:       String,
   /// The file with the picture of the album.
   pub(super) cover:       Option<String>,
   pub(super) is_playing:  bool,
   pub(super) duration_ms: u64,
   pub(super) place:       Option<Place>,
   pub(super) shuffle:     Option<bool>,
   pub(super) repeat:      Option<Repeat>,
   pub(super) can_seek:    bool,
}

impl Report {
   fn is_same_song(&self, other: &Self) -> bool {
      (&self.title, &self.artist, &self.album) == (&other.title, &other.artist, &other.album)
   }

   fn switches(&self) -> Switches {
      Switches {
         is_playing: self.is_playing,
         shuffle:    self.shuffle,
         repeat:     self.repeat,
      }
   }
}

/// What the buttons change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Switches {
   is_playing: bool,
   shuffle:    Option<bool>,
   repeat:     Option<Repeat>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Clock {
   ms:      u64,
   at:      u64,
   runs:    bool,
   /// The newest word of Spotify that is in here.
   said_at: u64,
}

impl Clock {
   const fn read(self, now: u64) -> u64 {
      if self.runs {
         self.ms + now.saturating_sub(self.at)
      } else {
         self.ms
      }
   }

   const fn said(place: Place, runs: bool) -> Self {
      Self {
         ms: place.ms,
         at: place.at,
         runs,
         said_at: place.at,
      }
   }

   const fn turned(self, runs: bool, now: u64) -> Self {
      Self {
         ms: self.read(now),
         at: now,
         runs,
         said_at: self.said_at,
      }
   }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Now {
   song:  Report,
   clock: Clock,
   /// What was clicked, and until when it counts.
   held:  Option<(Switches, u64)>,
}

impl Now {
   pub(super) fn follow(before: Option<&Self>, mut song: Report, now: u64) -> Self {
      let same = before.filter(|b| b.song.is_same_song(&song));
      let held = same.and_then(|b| b.held).filter(|&(clicked, until)| {
         let waits = now < until && clicked != song.switches();
         if waits {
            song.is_playing = clicked.is_playing;
            song.shuffle = clicked.shuffle;
            song.repeat = clicked.repeat;
         }
         waits
      });
      let runs = song.is_playing;
      let last_word = before.map_or(0, |b| b.clock.said_at);
      let news = song.place.filter(|place| place.at > last_word);
      let clock = match (news, same) {
         (Some(place), _) => Clock::said(place, runs),
         (None, Some(b)) if b.clock.runs == runs => b.clock,
         (None, Some(b)) => b.clock.turned(runs, now),
         // The place still belongs to the song before.
         (None, None) => {
            Clock {
               ms: 0,
               at: now,
               runs,
               said_at: last_word,
            }
         },
      };
      Self { song, clock, held }
   }

   pub(super) const fn song(&self) -> &Report {
      &self.song
   }

   pub(super) fn position(&self, now: u64) -> u64 {
      let ms = self.clock.read(now);
      match self.song.duration_ms {
         0 => ms,
         end => ms.min(end),
      }
   }

   /// Whether both look the same, apart from the time.
   pub(super) fn looks_like(&self, other: &Self) -> bool {
      let still = |song: &Report| {
         Report {
            place: None,
            ..song.clone()
         }
      };
      still(&self.song) == still(&other.song)
   }

   pub(super) fn seek(&mut self, ms: u64, now: u64) {
      self.clock = Clock {
         ms,
         at: now,
         runs: self.song.is_playing,
         said_at: self.clock.said_at.max(now),
      };
   }

   pub(super) fn toggle(&mut self, now: u64) {
      self.song.is_playing = !self.song.is_playing;
      self.clock = self.clock.turned(self.song.is_playing, now);
      self.hold(now);
   }

   /// The new state, `None` where Spotify does not offer it.
   pub(super) fn toggle_shuffle(&mut self, now: u64) -> Option<bool> {
      let on = !self.song.shuffle?;
      self.song.shuffle = Some(on);
      self.hold(now);
      Some(on)
   }

   pub(super) fn turn_repeat(&mut self, now: u64) -> Option<Repeat> {
      let next = self.song.repeat?.next();
      self.song.repeat = Some(next);
      self.hold(now);
      Some(next)
   }

   fn hold(&mut self, now: u64) {
      self.held = Some((self.song.switches(), now + HOLD_MS));
   }
}
