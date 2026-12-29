//! Remembers what played last and how loud, Soloist forgets both when it ends.

use std::{
   fs,
   path::{
      Path,
      PathBuf,
   },
};

use serde_json::{
   Value,
   json,
};

use super::{
   super::cover,
   messages::Live,
};

const DEFAULT_VOLUME: u8 = 40;
/// Dragging the volume would write the file all the time otherwise.
const BETWEEN_SAVES_MS: u64 = 3_000;

#[derive(Debug)]
pub(super) struct Memory {
   file:               PathBuf,
   pub(super) context: Option<String>,
   pub(super) volume:  u8,
   is_saved:           bool,
   saved_at:           u64,
}

impl Memory {
   pub(super) fn load(dir: &Path) -> Self {
      let file = dir.join("last.json");
      let json: Value = fs::read(&file)
         .ok()
         .and_then(|bytes| serde_json::from_slice(&bytes).ok())
         .unwrap_or_default();
      let volume = json["volume"].as_u64().and_then(|percent| u8::try_from(percent).ok());
      Self {
         file,
         context: json["context"].as_str().map(str::to_owned),
         volume: volume.map_or(DEFAULT_VOLUME, |percent| percent.min(100)),
         is_saved: true,
         saved_at: 0,
      }
   }

   pub(super) fn update(&mut self, live: &Live) {
      let context = live.context.as_ref().or(self.context.as_ref());
      let volume = live.volume.unwrap_or(self.volume);
      if context != self.context.as_ref() || volume != self.volume {
         self.context = context.cloned();
         self.volume = volume;
         self.is_saved = false;
      }
   }

   pub(super) fn save(&mut self, time: u64) {
      if self.is_saved || time < self.saved_at + BETWEEN_SAVES_MS {
         return;
      }
      let json = json!({ "context": self.context, "volume": self.volume });
      if let Err(e) = cover::write(&self.file, json.to_string().as_bytes()) {
         log::info!("spotify player: could not remember the last song: {e:#}");
      }
      self.is_saved = true;
      self.saved_at = time;
   }
}
