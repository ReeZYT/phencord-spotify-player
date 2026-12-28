//! Downloads covers from Spotify.

use std::io::Read as _;

use anyhow::{
   Context as _,
   Result,
};

use super::super::cover::{
   self,
   Frame,
};

const MAX_BYTES: u64 = 1024 * 1024;
const RETRY_MS: u64 = 30_000;

/// Remembers the last cover, so it's only downloaded once per song.
#[derive(Default)]
pub(super) struct Covers {
   url:      String,
   /// `None` if the download failed.
   file:     Option<String>,
   retry_at: u64,
}

impl Covers {
   /// Path of the downloaded cover.
   pub(super) fn get(&mut self, agent: &ureq::Agent, url: String, time: u64) -> Option<String> {
      let is_done = self.url == url && (self.file.is_some() || time < self.retry_at);
      if !is_done {
         self.file = download(agent, &url)
            .inspect_err(|e| log::info!("spotify player: could not load the cover: {e:#}"))
            .ok();
         self.url = url;
         self.retry_at = time + RETRY_MS;
      }
      self.file.clone()
   }
}

fn download(agent: &ureq::Agent, url: &str) -> Result<String> {
   let dir = cover::dir().context("there is no cache folder")?;
   let mut bytes = Vec::new();
   agent
      .get(url)
      .call()?
      .into_reader()
      .take(MAX_BYTES)
      .read_to_end(&mut bytes)?;
   cover::save(&dir, &bytes, Frame::None)
}
