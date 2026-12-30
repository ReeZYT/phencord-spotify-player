//! Spotify on this PC, through Windows' media sessions. That's the same thing the
//! volume flyout uses, so it needs no login and no internet.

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
   System::UserProfile::GlobalizationPreferences,
   core::Result,
};

use super::super::{
   cover::{
      self,
      Frame,
   },
   state::{
      Position,
      Repeat,
      Song,
   },
   worker::Command,
};

/// Windows counts in steps of 100 ns since 1601.
const TICKS_PER_MS: i64 = 10_000;
const MS_1601_TO_1970: i64 = 11_644_473_600_000;
const MAX_COVER_BYTES: u64 = 8 * 1024 * 1024;
/// The cover often comes a bit later than the title, so try a few times.
const COVER_TRIES: u8 = 5;

pub(super) struct Windows {
   manager:          Manager,
   /// Title, artist and album that `cover` belongs to.
   cover_of:         [String; 3],
   cover:            Option<String>,
   cover_tries_left: u8,
}

/// Matches the normal app and the one from the Microsoft Store.
fn is_spotify(app: &str) -> bool {
   app.to_ascii_lowercase().contains("spotify")
}

/// Windows time to ms since 1970.
fn unix_ms(ticks: i64) -> Option<u64> {
   u64::try_from(ticks / TICKS_PER_MS - MS_1601_TO_1970).ok()
}

/// Length in Windows time to ms.
fn ms_of(ticks: i64) -> u64 {
   u64::try_from(ticks / TICKS_PER_MS).unwrap_or(0)
}

impl Windows {
   pub(super) fn connect() -> Result<Self> {
      Ok(Self {
         manager:          Manager::RequestAsync()?.join()?,
         cover_of:         Default::default(),
         cover:            None,
         cover_tries_left: 0,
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

   /// What's playing right now, `None` if Spotify is closed or idle.
   pub(super) fn poll(&mut self) -> Result<Option<Song>> {
      let Some(session) = self.session()? else {
         return Ok(None);
      };
      let playback = session.GetPlaybackInfo()?;
      let status = playback.PlaybackStatus()?;
      if status == Status::Closed || status == Status::Stopped {
         return Ok(None);
      }
      let properties = session.TryGetMediaPropertiesAsync()?.join()?;
      let names = [
         properties.Title()?.to_string_lossy(),
         properties.Artist()?.to_string_lossy(),
         properties.AlbumTitle()?.to_string_lossy(),
      ];
      if names[0].is_empty() {
         return Ok(None);
      }
      self.update_cover(&names, &properties);
      let can = playback.Controls()?;
      let timeline = session.GetTimelineProperties()?;
      let start = timeline.StartTime()?.Duration;
      let position = unix_ms(timeline.LastUpdatedTime()?.UniversalTime).map(|at| {
         Position {
            ms: ms_of(timeline.Position().map_or(0, |p| p.Duration) - start),
            at,
         }
      });
      let [title, artist, album] = names;
      Ok(Some(Song {
         title,
         artist,
         album,
         cover: self.cover.clone(),
         lyrics: None,
         is_playing: status == Status::Playing,
         duration_ms: ms_of(timeline.EndTime()?.Duration - start),
         position,
         // Windows returns an error if the value isn't known.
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
         // Windows doesn't know it, see `Source::update_volume`.
         volume: None,
         can_seek: can.IsPlaybackPositionEnabled()?,
         can_control: true,
         ..Song::default()
      }))
   }

   fn update_cover(&mut self, names: &[String; 3], properties: &Properties) {
      if self.cover_of != *names {
         self.cover_of.clone_from(names);
         self.cover_tries_left = COVER_TRIES;
         self.cover = None;
      }
      if self.cover_tries_left == 0 {
         return;
      }
      self.cover_tries_left -= 1;
      let Ok(bytes) = download_cover(properties) else {
         return;
      };
      let Some(dir) = cover::dir() else {
         return;
      };
      match cover::save_playing(&dir, &bytes, Frame::Spotify) {
         Ok(path) => self.cover = Some(path),
         Err(e) => log::warn!("spotify player: could not save the cover: {e:#}"),
      }
   }

   pub(super) fn run(&self, command: Command) -> Result<()> {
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
         // Windows can't change it, `Source::run` sends it to the web API.
         Command::Volume(_) => return Ok(()),
      };
      if !done.join()? {
         log::info!("spotify player: Spotify ignored {command:?}");
      }
      Ok(())
   }
}

fn download_cover(properties: &Properties) -> Result<Vec<u8>> {
   let stream = properties.Thumbnail()?.OpenReadAsync()?.join()?;
   let size = stream.Size()?.min(MAX_COVER_BYTES) as u32;
   let reader = DataReader::CreateDataReader(&stream)?;
   let mut bytes = vec![0; reader.LoadAsync(size)?.join()? as usize];
   reader.ReadBytes(&mut bytes)?;
   Ok(bytes)
}

/// The languages from Windows' settings, like `de-DE`. The favorite one is first.
pub(in super::super) fn languages() -> Vec<String> {
   GlobalizationPreferences::Languages()
      .map(|languages| languages.into_iter().map(|language| language.to_string_lossy()).collect())
      .unwrap_or_default()
}

/// Opens a website, or Spotify's window with `spotify:`.
pub(in super::super) fn open(link: &str) {
   if let Err(e) = std::process::Command::new("explorer.exe").arg(link).spawn() {
      log::warn!("spotify player: could not open {link}: {e}");
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn finds_both_versions_of_spotify() {
      assert!(is_spotify("Spotify.exe"));
      assert!(is_spotify("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"));
      assert!(!is_spotify("chrome.exe"));
   }

   #[test]
   fn converts_windows_time() {
      assert_eq!(unix_ms(0), None);
      assert_eq!(unix_ms(133_497_504_000_000_000), Some(1_705_276_800_000));
      assert_eq!((ms_of(15_000_000), ms_of(-1)), (1_500, 0));
   }
}
