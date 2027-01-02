//! Loads pictures for the preview, because Discord can only show them from files. They are
//! only loaded once and stay in Phencord's cache.

use std::{
   collections::HashMap,
   hash::{
      DefaultHasher,
      Hash as _,
      Hasher as _,
   },
   io::Read as _,
   path::PathBuf,
   sync::{
      LazyLock,
      Mutex,
      MutexGuard,
      PoisonError,
   },
   time::Duration,
};

use anyhow::{
   Context as _,
   Result,
   ensure,
};
use phencord_common::PhencordPaths;

use super::{
   activity::is_link,
   redraw,
};
use crate::plugins::spotify_player::cover;

const TIMEOUT: Duration = Duration::from_secs(15);
/// Discord doesn't take larger ones either.
const MAX_BYTES: u64 = 8 * 1024 * 1024;
/// How many are loaded at once.
const MOST: usize = 6;
/// Twice the size they are shown at, for high-DPI screens.
const LARGE: u32 = 192;
const SMALL: u32 = 96;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Picture {
   Loading,
   /// Paths of a large and a small version.
   Ready { large: String, small: String },
   Failed,
}

fn known() -> MutexGuard<'static, HashMap<String, Picture>> {
   static KNOWN: LazyLock<Mutex<HashMap<String, Picture>>> = LazyLock::new(Mutex::default);
   KNOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The picture behind this link. `None` if there is no link. With `can_load` it starts to
/// load, and redraws the window when it's there.
pub(super) fn get(url: &str, can_load: bool) -> Option<Picture> {
   let url = url.trim();
   if !is_link(url) {
      return None;
   }
   let mut known = known();
   if let Some(picture) = known.get(url) {
      return Some(picture.clone());
   }
   if let Some(picture) = paths(url).filter(|paths| paths.iter().all(|path| path.is_file())).and_then(ready) {
      known.insert(url.to_owned(), picture.clone());
      return Some(picture);
   }
   let is_busy = known.values().filter(|picture| **picture == Picture::Loading).count() >= MOST;
   if can_load && !is_busy && !cfg!(test) {
      let wanted = url.to_owned();
      let thread = std::thread::Builder::new().name("phencord-rpc-picture".to_owned()).spawn(move || load(wanted));
      let state = if thread.is_ok() { Picture::Loading } else { Picture::Failed };
      known.insert(url.to_owned(), state);
   }
   Some(Picture::Loading)
}

/// Tries the ones again that didn't work, for example because there was no internet.
pub(super) fn try_again() {
   known().retain(|_, picture| *picture != Picture::Failed);
}

fn load(url: String) {
   let picture = download(&url).unwrap_or_else(|e| {
      log::info!("better rpc: could not load a picture: {e:#}");
      Picture::Failed
   });
   known().insert(url, picture);
   redraw();
}

fn download(url: &str) -> Result<Picture> {
   let [large, small] = paths(url).context("there is no cache folder")?;
   let agent = ureq::AgentBuilder::new().timeout(TIMEOUT).redirects(3).https_only(true).build();
   let mut bytes = Vec::new();
   // Wikipedia doesn't answer without a name.
   let answer = agent.get(url).set("User-Agent", "Mozilla/5.0 (compatible; BetterCustomRPC/1.0)").call()?;
   answer.into_reader().take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
   ensure!(bytes.len() as u64 <= MAX_BYTES, "it's too large");
   cover::write(&large, &cover::square(&bytes, LARGE)?)?;
   cover::write(&small, &cover::square(&bytes, SMALL)?)?;
   ready([large, small]).context("path is not UTF-8")
}

fn ready([large, small]: [PathBuf; 2]) -> Option<Picture> {
   Some(Picture::Ready {
      large: large.to_str()?.to_owned(),
      small: small.to_str()?.to_owned(),
   })
}

/// Where the large and the small version of it are.
pub(super) fn paths(url: &str) -> Option<[PathBuf; 2]> {
   let dir = PhencordPaths::resolve().ok()?.cache_dir.join("better-custom-rpc");
   let mut hash = DefaultHasher::new();
   url.hash(&mut hash);
   let name = format!("{:016x}", hash.finish());
   Some(["large", "small"].map(|size| dir.join(format!("{name}-{size}.png"))))
}
