//! Spotify as Windows sees it: the same media session that the volume flyout
//! shows. It needs no sign-in and no token.

use std::time::{
   SystemTime,
   UNIX_EPOCH,
};

use windows::{
   Media::{
      Control::{
         GlobalSystemMediaTransportControlsSession as Session,
         GlobalSystemMediaTransportControlsSessionManager as Manager,
         GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
         GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
      },
      MediaPlaybackAutoRepeatMode as Mode,
   },
   Storage::Streams::DataReader,
   core::Result,
};

use super::{
   cover,
   state::{
      Place,
      Repeat,
      Report,
   },
   worker::Command,
};

/// Windows counts from 1601, and in 100 nanoseconds.
const TICKS_PER_MS: i64 = 10_000;
const MS_1601_TO_1970: i64 = 11_644_473_600_000;
/// A picture of an album has some 100 KiB.
const MAX_PICTURE: u64 = 8 * 1024 * 1024;
/// Spotify names a new song before it has the picture.
const LOOKS_FOR_PICTURE: u8 = 5;

pub(super) struct Spotify {
   manager:    Manager,
   song:       [String; 3],
   cover:      Option<String>,
   looks_left: u8,
}

pub(super) fn now_ms() -> u64 {
   SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |d| d.as_millis() as u64)
}

/// The desktop app and the one from the Store.
fn is_spotify(app: &str) -> bool {
   app.to_ascii_lowercase().contains("spotify")
}

fn unix_ms(ticks: i64) -> Option<u64> {
   u64::try_from(ticks / TICKS_PER_MS - MS_1601_TO_1970).ok()
}

fn ms_of(ticks: i64) -> u64 {
   u64::try_from(ticks / TICKS_PER_MS).unwrap_or(0)
}

impl Spotify {
   pub(super) fn open() -> Result<Self> {
      Ok(Self {
         manager:    Manager::RequestAsync()?.join()?,
         song:       Default::default(),
         cover:      None,
         looks_left: 0,
      })
   }

   fn session(&self) -> Result<Option<Session>> {
      for session in self.manager.GetSessions()? {
         if is_spotify(&session.SourceAppUserModelId()?.to_string_lossy()) {
            return Ok(Some(session));
         }
      }
      Ok(None)
   }

   /// `None` while Spotify is closed or has nothing to play.
   pub(super) fn look(&mut self) -> Result<Option<Report>> {
      let Some(session) = self.session()? else {
         return Ok(None);
      };
      let playback = session.GetPlaybackInfo()?;
      let status = playback.PlaybackStatus()?;
      if status == Status::Closed || status == Status::Stopped {
         return Ok(None);
      }
      let properties = session.TryGetMediaPropertiesAsync()?.join()?;
      let song = [
         properties.Title()?.to_string_lossy(),
         properties.Artist()?.to_string_lossy(),
         properties.AlbumTitle()?.to_string_lossy(),
      ];
      if song[0].is_empty() {
         return Ok(None);
      }
      self.find_cover(&song, &properties);
      let can = playback.Controls()?;
      let timeline = session.GetTimelineProperties()?;
      let start = timeline.StartTime()?.Duration;
      let place = unix_ms(timeline.LastUpdatedTime()?.UniversalTime).map(|at| {
         Place {
            ms: ms_of(timeline.Position().map_or(0, |p| p.Duration) - start),
            at,
         }
      });
      let [title, artist, album] = song;
      Ok(Some(Report {
         title,
         artist,
         album,
         cover: self.cover.clone(),
         is_playing: status == Status::Playing,
         duration_ms: ms_of(timeline.EndTime()?.Duration - start),
         place,
         // An empty value is an error here, it means that nobody knows.
         shuffle: can
            .IsShuffleEnabled()?
            .then(|| playback.IsShuffleActive().and_then(|on| on.Value()).unwrap_or(false)),
         repeat: can.IsRepeatEnabled()?.then(|| {
            match playback.AutoRepeatMode().and_then(|mode| mode.Value()) {
               Ok(Mode::List) => Repeat::All,
               Ok(Mode::Track) => Repeat::One,
               _ => Repeat::Off,
            }
         }),
         can_seek: can.IsPlaybackPositionEnabled()?,
      }))
   }

   fn find_cover(&mut self, song: &[String; 3], properties: &Properties) {
      if self.song != *song {
         self.song.clone_from(song);
         self.looks_left = LOOKS_FOR_PICTURE;
         self.cover = None;
      }
      if self.looks_left == 0 {
         return;
      }
      self.looks_left -= 1;
      let Ok(bytes) = picture(properties) else {
         return;
      };
      let Some(dir) = cover::dir() else {
         return;
      };
      match cover::store(&dir, &bytes) {
         Ok(path) => self.cover = Some(path),
         Err(e) => log::warn!("spotify player: the cover cannot be shown: {e:#}"),
      }
   }

   pub(super) fn obey(&self, command: Command) -> Result<()> {
      let Some(session) = self.session()? else {
         return Ok(());
      };
      let done = match command {
         Command::Toggle => session.TryTogglePlayPauseAsync()?,
         Command::Previous => session.TrySkipPreviousAsync()?,
         Command::Next => session.TrySkipNextAsync()?,
         Command::Shuffle(on) => session.TryChangeShuffleActiveAsync(on)?,
         Command::Repeat(repeat) => {
            session.TryChangeAutoRepeatModeAsync(match repeat {
               Repeat::Off => Mode::None,
               Repeat::All => Mode::List,
               Repeat::One => Mode::Track,
            })?
         },
         Command::Seek(ms) => {
            let ticks = i64::try_from(ms).unwrap_or(0) * TICKS_PER_MS;
            session.TryChangePlaybackPositionAsync(ticks)?
         },
      };
      if !done.join()? {
         log::info!("spotify player: Spotify did not take {command:?}");
      }
      Ok(())
   }
}

fn picture(properties: &Properties) -> Result<Vec<u8>> {
   let stream = properties.Thumbnail()?.OpenReadAsync()?.join()?;
   let size = stream.Size()?.min(MAX_PICTURE) as u32;
   let reader = DataReader::CreateDataReader(&stream)?;
   let mut bytes = vec![0; reader.LoadAsync(size)?.join()? as usize];
   reader.ReadBytes(&mut bytes)?;
   Ok(bytes)
}

/// Shows Spotify's window, the way a link of Spotify does.
pub(super) fn open_spotify() {
   if let Err(e) = std::process::Command::new("explorer.exe")
      .arg("spotify:")
      .spawn()
   {
      log::warn!("spotify player: Spotify does not open: {e}");
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn both_kinds_of_spotify_are_found() {
      assert!(is_spotify("Spotify.exe"));
      assert!(is_spotify("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"));
      assert!(!is_spotify("chrome.exe"));
   }

   #[test]
   fn the_clock_of_windows_becomes_ours() {
      assert_eq!(unix_ms(0), None);
      assert_eq!(unix_ms(133_497_504_000_000_000), Some(1_705_276_800_000));
      assert_eq!((ms_of(15_000_000), ms_of(-1)), (1_500, 0));
   }
}
