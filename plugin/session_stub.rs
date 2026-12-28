//! Does nothing. There are no media sessions outside of Windows, but the code
//! should still compile there.

use super::{
   state::Song,
   worker::Command,
};

pub(super) struct Spotify;

pub(super) fn now_ms() -> u64 {
   std::time::SystemTime::now()
      .duration_since(std::time::UNIX_EPOCH)
      .map_or(0, |d| d.as_millis() as u64)
}

impl Spotify {
   pub(super) fn connect() -> Result<Self, &'static str> {
      Err("only works on Windows")
   }

   pub(super) fn poll(&mut self) -> Result<Option<Song>, &'static str> {
      Ok(None)
   }

   pub(super) fn run(&self, _command: Command) -> Result<(), &'static str> {
      Ok(())
   }
}

pub(super) fn open_spotify() {}
