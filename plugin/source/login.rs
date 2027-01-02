//! Access to Spotify through the account that is linked to Discord (User
//! Settings > Connections). Discord hands out a token for it, the same one its
//! own Spotify features use.
//!
//! The token is only kept in memory and only sent to Spotify. Don't log it.

use std::{
   sync::mpsc,
   time::Duration,
};

use serde_json::Value;

use crate::plugins::api::actions::{
   Method,
   RestError,
   rest,
};

const DISCORD_TIMEOUT: Duration = Duration::from_secs(8);
/// Discord may not be logged in yet right after the start, so the first tries
/// are quick. The pause doubles every time.
const FIRST_RETRY_MS: u64 = 1_000;
const MAX_RETRY_MS: u64 = 15_000;
const RETRY_NOT_LINKED_MS: u64 = 5 * 60_000;

#[derive(Debug, PartialEq, Eq)]
enum Problem {
   NotLinked,
   NoAnswer(String),
}

impl Problem {
   fn during(self, request: &str) -> Self {
      match self {
         Self::NoAnswer(why) => Self::NoAnswer(format!("{request}: {why}")),
         Self::NotLinked => Self::NotLinked,
      }
   }
}

#[derive(Default)]
pub(in super::super) struct Login {
   token:    Option<String>,
   /// Don't bother Discord again before this.
   retry_at: u64,
   /// How often Discord gave no answer in a row.
   failures: u32,
}

impl Login {
   /// The current token, asks Discord for one if there is none.
   pub(in super::super) fn token(&mut self, time: u64) -> Option<String> {
      if self.token.is_none() && time >= self.retry_at {
         match ask_discord() {
            Ok(token) => {
               log::info!("spotify player: got access to Spotify from Discord");
               self.token = Some(token);
               self.failures = 0;
            },
            Err(Problem::NotLinked) => {
               log::info!("spotify player: no Spotify account is linked to Discord");
               self.retry_at = time + RETRY_NOT_LINKED_MS;
            },
            Err(Problem::NoAnswer(why)) => {
               log::info!("spotify player: Discord gave no access to Spotify: {why}");
               self.retry_at = time + pause_after(self.failures);
               self.failures += 1;
            },
         }
      }
      self.token.clone()
   }

   /// Tokens are only valid for an hour, call this when Spotify refuses one.
   pub(in super::super) fn token_expired(&mut self, time: u64) {
      self.token = None;
      // If Spotify refuses the new one as well this keeps us from asking nonstop.
      self.retry_at = time + 1_000;
   }

   /// Whether there is a token or it's time to ask for one.
   pub(super) const fn is_ready(&self, time: u64) -> bool {
      self.token.is_some() || time >= self.retry_at
   }

   pub(super) const fn has_token(&self) -> bool {
      self.token.is_some()
   }

   #[cfg(test)]
   pub(in super::super) fn with_token(token: &str) -> Self {
      Self {
         token:    Some(token.to_owned()),
         retry_at: u64::MAX,
         failures: 0,
      }
   }
}

pub(in super::super) fn pause_after(failures: u32) -> u64 {
   (FIRST_RETRY_MS << failures.min(10)).min(MAX_RETRY_MS)
}

fn ask_discord() -> Result<String, Problem> {
   let connections = get("/users/@me/connections").map_err(|e| e.during("connections"))?;
   let id = spotify_account(&connections).ok_or(Problem::NotLinked)?;
   let answer = get(&format!("{}/access-token", path_of_account(id))).map_err(|e| e.during("access token"))?;
   answer["access_token"]
      .as_str()
      .map(str::to_owned)
      .ok_or_else(|| Problem::NoAnswer("no token in the answer".to_owned()))
}

fn spotify_account(connections: &Value) -> Option<&str> {
   linked_account(connections)?["id"].as_str()
}

/// Everything Discord knows about the Spotify account in `connections`.
pub(in super::super) fn linked_account(connections: &Value) -> Option<&Value> {
   connections.as_array()?.iter().find(|c| c["type"] == "spotify" && c["revoked"] != true)
}

/// Where Discord has the Spotify account with this id.
pub(in super::super) fn path_of_account(id: &str) -> String {
   format!("/users/@me/connections/spotify/{}", url_encode(id))
}

/// Sends a request through Discord's own client and waits for the answer.
fn get(path: &str) -> Result<Value, Problem> {
   let (sender, receiver) = mpsc::channel();
   let is_sent = rest(Method::Get, path, None, move |answer| {
      let _ = sender.send(answer);
   });
   if !is_sent {
      return Err(Problem::NoAnswer("Discord is not ready".to_owned()));
   }
   let answer = receiver
      .recv_timeout(DISCORD_TIMEOUT)
      .map_err(|_| Problem::NoAnswer("timeout".to_owned()))?
      .map_err(|e| Problem::NoAnswer(describe(&e)))?;
   serde_json::from_slice(&answer.body)
      .map_err(|_| Problem::NoAnswer("the answer is not JSON".to_owned()))
}

pub(in super::super) fn describe(error: &RestError) -> String {
   match error {
      RestError::Api {
         code,
         message,
         status,
      } => format!("{status}, {message} ({code})"),
      RestError::Status(status, _) => format!("status {status}"),
      RestError::RateLimited { retry_after } => format!("rate limited for {retry_after} s"),
      RestError::Transport => "the request failed".to_owned(),
   }
}

/// Old Spotify user names can contain all kinds of characters.
fn url_encode(text: &str) -> String {
   text
      .bytes()
      .map(|b| {
         if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            char::from(b).to_string()
         } else {
            format!("%{b:02X}")
         }
      })
      .collect()
}

#[cfg(test)]
mod tests {
   use serde_json::json;

   use super::*;

   #[test]
   fn finds_the_linked_account() {
      let connections = json!([
         { "type": "steam", "id": "1" },
         { "type": "spotify", "id": "old", "revoked": true },
         { "type": "spotify", "id": "lukas", "revoked": false },
      ]);
      assert_eq!(spotify_account(&connections), Some("lukas"));
      assert_eq!(spotify_account(&json!([{ "type": "steam", "id": "1" }])), None);
      assert_eq!(spotify_account(&json!({ "message": "401" })), None);
   }

   #[test]
   fn first_tries_are_quick() {
      let pauses: Vec<_> = (0..6).map(pause_after).collect();
      assert_eq!(pauses, [1_000, 2_000, 4_000, 8_000, 15_000, 15_000]);
      assert_eq!(pause_after(u32::MAX), 15_000);
   }

   #[test]
   fn encodes_user_names() {
      assert_eq!(url_encode("lukas_1.2-x"), "lukas_1.2-x");
      assert_eq!(url_encode("a/b ü"), "a%2Fb%20%C3%BC");
   }

   #[test]
   fn an_expired_token_is_not_used_again() {
      let mut login = Login::with_token("abc");
      assert_eq!(login.token(0).as_deref(), Some("abc"));
      login.token_expired(5_000);
      assert_eq!(login.token(5_500), None);
   }
}
