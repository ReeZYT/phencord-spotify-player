//! Downloads covers from Spotify.

use std::{
   io::Read as _,
   sync::mpsc::{
      self,
      Receiver,
      TryRecvError,
   },
};

use anyhow::{
   Context as _,
   Result,
};

use super::super::{
   cover::{
      self,
      Frame,
   },
   worker,
};

/// Spotify's links say which size it is, 300 and 640 pixels here.
const NORMAL: &str = "/ab67616d00001e02";
const LARGE: &str = "/ab67616d0000b273";
const MAX_BYTES: u64 = 1024 * 1024;
const RETRY_MS: u64 = 30_000;

/// Remembers the last cover, so it's only downloaded once per song.
#[derive(Default)]
pub(super) struct Covers {
   url:      String,
   /// `None` if the download failed.
   file:     Option<String>,
   retry_at: u64,
   /// The answer of the thread that downloads it.
   loading:  Option<Receiver<Option<String>>>,
}

impl Covers {
   /// Path of the downloaded cover. It's the one of the old song until the new one
   /// is there, so nobody has to wait for it.
   pub(super) fn get(&mut self, agent: &ureq::Agent, url: String, time: u64) -> Option<String> {
      let is_known = self.url == url
         && (self.file.is_some() || self.loading.is_some() || time < self.retry_at);
      if !is_known {
         self.loading = start(agent.clone(), url.clone());
         self.url = url;
         self.retry_at = time + RETRY_MS;
      }
      match self.loading.as_ref().map(Receiver::try_recv) {
         Some(Err(TryRecvError::Empty)) | None => {},
         Some(answer) => {
            self.file = answer.ok().flatten();
            self.loading = None;
         },
      }
      self.file.clone()
   }
}

fn start(agent: ureq::Agent, url: String) -> Option<Receiver<Option<String>>> {
   let (sender, receiver) = mpsc::channel();
   let thread = std::thread::Builder::new()
      .name("phencord-spotify-cover".to_owned())
      .spawn(move || {
         let file = download_playing(&agent, &url)
            .inspect_err(|e| log::info!("spotify player: could not load the cover: {e:#}"))
            .ok();
         // Nobody wants it anymore if the song has changed in the meantime.
         if sender.send(file).is_ok() {
            worker::hurry();
         }
      });
   thread
      .inspect_err(|e| log::warn!("spotify player: could not start the thread for the cover: {e}"))
      .is_ok()
      .then_some(receiver)
}

/// Returns the path of the smaller copy that Discord can show.
pub(in super::super) fn download(agent: &ureq::Agent, url: &str) -> Result<String> {
   let dir = cover::dir().context("there is no cache folder")?;
   cover::save(&dir, &load(agent, url)?, Frame::None)
}

/// The same for the song that plays, that one is also shown large.
fn download_playing(agent: &ureq::Agent, url: &str) -> Result<String> {
   let dir = cover::dir().context("there is no cache folder")?;
   let bytes = load(agent, &url.replace(NORMAL, LARGE)).or_else(|_| load(agent, url))?;
   cover::save_playing(&dir, &bytes, Frame::None)
}

fn load(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>> {
   let mut bytes = Vec::new();
   agent
      .get(url)
      .call()?
      .into_reader()
      .take(MAX_BYTES)
      .read_to_end(&mut bytes)?;
   Ok(bytes)
}

#[cfg(test)]
mod tests {
   use std::{
      net::TcpListener,
      time::{
         Duration,
         Instant,
      },
   };

   use super::*;

   #[test]
   fn nobody_waits_for_a_cover() {
      // Never answers.
      let listener = TcpListener::bind("127.0.0.1:0").unwrap();
      let url = format!("http://{}/new", listener.local_addr().unwrap());
      let mut covers = Covers {
         url: "old".to_owned(),
         file: Some("old.png".to_owned()),
         ..Covers::default()
      };
      let started = Instant::now();
      let mut get = || covers.get(&super::super::agent(), url.clone(), 0);
      assert_eq!(get().as_deref(), Some("old.png"));
      assert_eq!(get().as_deref(), Some("old.png"));
      assert!(started.elapsed() < Duration::from_secs(1));
      // The download has failed.
      drop(listener);
      let until = Instant::now() + Duration::from_secs(20);
      while get().is_some() {
         assert!(Instant::now() < until);
         std::thread::sleep(Duration::from_millis(20));
      }
   }
}
