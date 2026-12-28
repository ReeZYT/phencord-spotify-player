//! Spotify on any other device, through Spotify's web API.
//!
//! Reading works for everyone, but Spotify only lets Premium users control the
//! playback this way.

use std::{
   io::Read as _,
   time::Duration,
};

use super::{
   super::{
      cover::{
         self,
         Frame,
      },
      state::{
         Repeat,
         Song,
      },
      worker::Command,
   },
   RemoteSong,
   login::Login,
   now_ms,
   playback::{
      Playback,
      parse,
   },
};

const API: &str = "https://api.spotify.com/v1/me/player";
const TIMEOUT: Duration = Duration::from_secs(6);
const MAX_ANSWER_BYTES: u64 = 1024 * 1024;

// How often to ask. The time keeps running in between, see `state`.
const WHILE_PLAYING_MS: u64 = 5_000;
const WHILE_PAUSED_MS: u64 = 10_000;
const WHILE_NOTHING_MS: u64 = 20_000;
/// After a click ask more often for a moment, so the player is right quickly.
const AFTER_CLICK_MS: u64 = 1_000;
const CLICK_LASTS_MS: u64 = 4_000;
const MAX_RETRY_MS: u64 = 60_000;
/// Keep showing the song if a request fails, but not forever.
const MAX_FAILURES: u64 = 3;

#[derive(Debug)]
enum Answer {
   Playback(Playback),
   Nothing,
   TokenExpired,
   RateLimited { retry_ms: u64 },
   Failed(String),
}

pub(super) struct Connect {
   api:         String,
   agent:       ureq::Agent,
   login:       Login,
   current:     Option<RemoteSong>,
   next_poll:   u64,
   click_until: u64,
   failures:    u64,
   /// Url and file of the last cover.
   cover:       Option<(String, String)>,
}

impl Connect {
   pub(super) fn new() -> Self {
      Self::with(API, Login::default())
   }

   fn with(api: &str, login: Login) -> Self {
      Self {
         api: api.to_owned(),
         agent: ureq::AgentBuilder::new().timeout(TIMEOUT).redirects(0).build(),
         login,
         current: None,
         next_poll: 0,
         click_until: 0,
         failures: 0,
         cover: None,
      }
   }

   /// Asks Spotify if it's time to, otherwise returns the last answer.
   pub(super) fn poll(&mut self, time: u64) -> Option<RemoteSong> {
      if time >= self.next_poll {
         let pause = self.refresh(time);
         self.next_poll = time + pause;
      }
      self.current.clone()
   }

   /// Returns how long to wait until the next time.
   fn refresh(&mut self, time: u64) -> u64 {
      let Some(token) = self.login.token(time) else {
         self.current = None;
         return AFTER_CLICK_MS;
      };
      let answer = self.ask(&token);
      if !matches!(answer, Answer::Failed(_)) {
         self.failures = 0;
      }
      match answer {
         Answer::Playback(playback) => {
            let pause = if time < self.click_until {
               AFTER_CLICK_MS
            } else {
               pause_after(&playback.song)
            };
            self.current = Some(self.with_cover(playback));
            pause
         },
         Answer::Nothing => {
            self.current = None;
            WHILE_NOTHING_MS
         },
         Answer::TokenExpired => {
            self.login.token_expired(time);
            AFTER_CLICK_MS
         },
         Answer::RateLimited { retry_ms } => {
            log::info!("spotify player: too many requests, waiting {retry_ms} ms");
            retry_ms
         },
         Answer::Failed(why) => {
            log::info!("spotify player: Spotify's web API didn't answer: {why}");
            self.failures += 1;
            if self.failures >= MAX_FAILURES {
               self.current = None;
            }
            (self.failures * WHILE_PLAYING_MS).min(MAX_RETRY_MS)
         },
      }
   }

   fn ask(&self, token: &str) -> Answer {
      let sent_at = now_ms();
      let answer = self
         .agent
         .get(&self.api)
         .query("additional_types", "track,episode")
         .set("Authorization", &format!("Bearer {token}"))
         .call();
      let answer = match answer {
         Ok(answer) if answer.status() == 204 => return Answer::Nothing,
         Ok(answer) => answer,
         Err(e) => return problem(e),
      };
      // Roughly when Spotify looked at the position.
      let at = sent_at.midpoint(now_ms());
      match serde_json::from_reader(answer.into_reader().take(MAX_ANSWER_BYTES)) {
         Ok(json) => parse(&json, at).map_or(Answer::Nothing, Answer::Playback),
         Err(e) => Answer::Failed(e.to_string()),
      }
   }

   fn with_cover(&mut self, playback: Playback) -> RemoteSong {
      let mut song = playback.song;
      if let Some(url) = playback.cover_url {
         if self.cover.as_ref().is_none_or(|(of, _)| *of != url) {
            self.cover = self
               .download_cover(&url)
               .inspect_err(|e| log::info!("spotify player: could not load the cover: {e:#}"))
               .ok()
               .map(|file| (url, file));
         }
         song.cover = self.cover.as_ref().map(|(_, file)| file.clone());
      }
      RemoteSong {
         song,
         is_this_pc: playback.computer.is_some_and(|name| is_this_pc(&name)),
      }
   }

   fn download_cover(&self, url: &str) -> anyhow::Result<String> {
      let dir = cover::dir().ok_or_else(|| anyhow::anyhow!("there is no cache folder"))?;
      let mut bytes = Vec::new();
      self
         .agent
         .get(url)
         .call()?
         .into_reader()
         .take(MAX_ANSWER_BYTES)
         .read_to_end(&mut bytes)?;
      cover::save(&dir, &bytes, Frame::None)
   }

   pub(super) fn run(&mut self, command: Command, time: u64) {
      let Some(token) = self.login.token(time) else {
         return;
      };
      let Some(current) = &mut self.current else {
         return;
      };
      let (method, path) = request_for(command, current.song.is_playing);
      let answer = self
         .agent
         .request(method, &format!("{}{path}", self.api))
         .set("Authorization", &format!("Bearer {token}"))
         .send_bytes(&[]);
      match answer {
         Ok(_) => apply(command, &mut current.song),
         Err(ureq::Error::Status(401, _)) => self.login.token_expired(time),
         Err(ureq::Error::Status(403, answer)) => {
            let why = refusal(answer);
            log::info!("spotify player: Spotify refused {command:?}: {why}");
         },
         Err(e) => log::info!("spotify player: {command:?} failed: {e}"),
      }
      self.next_poll = time + AFTER_CLICK_MS;
      self.click_until = time + CLICK_LASTS_MS;
   }
}

fn pause_after(song: &Song) -> u64 {
   if !song.is_playing {
      return WHILE_PAUSED_MS;
   }
   let position = song.position.map_or(0, |position| position.ms);
   match song.duration_ms.saturating_sub(position) {
      0 => WHILE_PLAYING_MS,
      // Right after the end of the song there's a new one.
      left => WHILE_PLAYING_MS.min(left + 500),
   }
}

fn problem(error: ureq::Error) -> Answer {
   match error {
      ureq::Error::Status(401, _) => Answer::TokenExpired,
      ureq::Error::Status(429, answer) => {
         let seconds = answer.header("Retry-After").and_then(|s| s.parse().ok());
         Answer::RateLimited {
            retry_ms: seconds.unwrap_or(30_u64).saturating_mul(1_000).max(AFTER_CLICK_MS),
         }
      },
      ureq::Error::Status(status, _) => Answer::Failed(format!("status {status}")),
      ureq::Error::Transport(e) => Answer::Failed(e.kind().to_string()),
   }
}

/// Why Spotify doesn't do what we asked for, `PREMIUM_REQUIRED` for example.
fn refusal(answer: ureq::Response) -> String {
   let json: serde_json::Value =
      serde_json::from_reader(answer.into_reader().take(MAX_ANSWER_BYTES)).unwrap_or_default();
   json["error"]["reason"].as_str().unwrap_or("no reason given").to_owned()
}

fn request_for(command: Command, is_playing: bool) -> (&'static str, String) {
   match command {
      Command::Toggle if is_playing => ("PUT", "/pause".to_owned()),
      Command::Toggle => ("PUT", "/play".to_owned()),
      Command::Previous => ("POST", "/previous".to_owned()),
      Command::Next => ("POST", "/next".to_owned()),
      Command::Shuffle(on) => ("PUT", format!("/shuffle?state={on}")),
      Command::Repeat(repeat) => {
         let state = match repeat {
            Repeat::Off => "off",
            Repeat::All => "context",
            Repeat::One => "track",
         };
         ("PUT", format!("/repeat?state={state}"))
      },
      Command::Seek(ms) => ("PUT", format!("/seek?position_ms={ms}")),
   }
}

/// Spotify needs a moment to report the change, so remember it ourselves.
const fn apply(command: Command, song: &mut Song) {
   match command {
      Command::Toggle => song.is_playing = !song.is_playing,
      Command::Shuffle(on) => song.shuffle = Some(on),
      Command::Repeat(repeat) => song.repeat = Some(repeat),
      Command::Previous | Command::Next | Command::Seek(_) => {},
   }
}

/// Spotify names computers after their network name.
fn is_this_pc(name: &str) -> bool {
   std::env::var("COMPUTERNAME").is_ok_and(|pc| pc.eq_ignore_ascii_case(name))
}

#[cfg(test)]
#[path = "connect_tests.rs"]
mod tests;
