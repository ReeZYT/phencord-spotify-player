//! Only Windows tells about the song so far. The plugin is off elsewhere.

use super::{
   state::Report,
   worker::Command,
};

pub(super) struct Spotify;

pub(super) fn now_ms() -> u64 {
   std::time::SystemTime::now()
      .duration_since(std::time::UNIX_EPOCH)
      .map_or(0, |d| d.as_millis() as u64)
}

impl Spotify {
   pub(super) fn open() -> Result<Self, &'static str> {
      Err("there is no media session here")
   }

   pub(super) fn look(&mut self) -> Result<Option<Report>, &'static str> {
      Ok(None)
   }

   pub(super) fn obey(&self, _command: Command) -> Result<(), &'static str> {
      Ok(())
   }
}

pub(super) fn open_spotify() {}
