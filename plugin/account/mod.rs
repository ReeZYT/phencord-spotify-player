//! A login of our own, because Spotify doesn't let Discord change playlists. It
//! needs the client id of an app that everyone creates for themselves.
//!
//! - `sign_in` asks for the permission in the browser
//! - `spotify` turns what comes back into tokens
//! - this file keeps the tokens and says how far the login is
//!
//! The long-lived token is saved next to Soloist's data. Never log any of them.

mod sign_in;
mod spotify;
#[cfg(test)] mod tests;

use std::{
   fs,
   path::PathBuf,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
};

use serde_json::{
   Value,
   json,
};
use spotify::{
   Refused,
   Tokens,
};

use super::{
   cover,
   files,
   library,
   source::{
      agent,
      now_ms,
   },
   worker,
};

/// Get a new one if it's only valid for this long.
const TOO_SHORT_MS: u64 = 60_000;
const RETRY_MS: u64 = 15_000;
const ID_LENGTH: usize = 32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Status {
   /// There is no client id in the settings.
   #[default]
   Off,
   WrongId,
   SignedOut,
   /// The browser is open.
   Waiting,
   Failed,
   SignedIn,
   /// The same, but an older version has asked for less.
   Outdated,
}

struct Shared {
   client_id:  String,
   status:     Status,
   /// Goes up when an old login doesn't count anymore.
   generation: u64,
   tokens:     Option<Tokens>,
   /// What we may do with them, see [`sign_in::SCOPES`].
   scopes:     String,
   /// Don't ask for a new token before this.
   retry_at:   u64,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared {
   client_id:  String::new(),
   status:     Status::Off,
   generation: 0,
   tokens:     None,
   scopes:     String::new(),
   retry_at:   0,
});

fn shared() -> MutexGuard<'static, Shared> {
   SHARED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn file() -> Option<PathBuf> {
   Some(files::dir()?.join("login.json"))
}

pub(super) fn status() -> Status {
   shared().status
}

pub(super) fn is_signed_in() -> bool {
   matches!(status(), Status::SignedIn | Status::Outdated)
}

/// Uses the client id from the settings, an empty one turns it off.
pub(super) fn configure(client_id: &str) {
   let client_id = client_id.trim();
   let mut shared = shared();
   if shared.client_id == client_id && (shared.status != Status::Off || client_id.is_empty()) {
      return;
   }
   client_id.clone_into(&mut shared.client_id);
   shared.generation += 1;
   shared.retry_at = 0;
   let (tokens, scopes) = saved(client_id).unzip();
   shared.tokens = tokens;
   shared.scopes = scopes.unwrap_or_default();
   shared.status = if client_id.is_empty() {
      Status::Off
   } else if client_id.len() != ID_LENGTH || !client_id.bytes().all(|b| b.is_ascii_alphanumeric()) {
      Status::WrongId
   } else if shared.tokens.is_some() {
      if shared.scopes == sign_in::SCOPES { Status::SignedIn } else { Status::Outdated }
   } else {
      Status::SignedOut
   };
}

/// Nothing is forgotten, `configure` turns it on again.
pub(super) fn stop() {
   let mut shared = shared();
   shared.generation += 1;
   shared.status = Status::Off;
   shared.tokens = None;
}

/// Forgets the login. Spotify only forgets it on the page of your account.
pub(super) fn sign_out() {
   let mut shared = shared();
   if !matches!(shared.status, Status::SignedIn | Status::Outdated) {
      return;
   }
   shared.generation += 1;
   shared.status = Status::SignedOut;
   shared.tokens = None;
   drop(shared);
   if let Some(Err(e)) = file().map(fs::remove_file) {
      log::warn!("spotify player: could not delete the login: {e}");
   }
   library::signed_out();
}

/// The login from last time, if it was made with the same app. The other one is
/// what we may do with it.
fn saved(client_id: &str) -> Option<(Tokens, String)> {
   from_file(&serde_json::from_slice(&fs::read(file()?).ok()?).ok()?, client_id)
}

fn from_file(json: &Value, client_id: &str) -> Option<(Tokens, String)> {
   let refresh = json["refresh_token"].as_str()?;
   let scopes = json["scopes"].as_str()?;
   (json["client_id"] == client_id).then(|| (Tokens::to_renew(refresh), scopes.to_owned()))
}

fn to_file(client_id: &str, tokens: &Tokens, scopes: &str) -> Value {
   json!({
      "client_id": client_id,
      "scopes": scopes,
      "refresh_token": tokens.refresh,
   })
}

fn save(client_id: &str, tokens: &Tokens, scopes: &str) {
   let Some(file) = file() else {
      return;
   };
   if let Err(e) = cover::write(&file, to_file(client_id, tokens, scopes).to_string().as_bytes()) {
      log::warn!("spotify player: could not save the login: {e:#}");
   }
}

/// Opens the browser. It's done when the status changes.
pub(super) fn start_sign_in() {
   let mut shared = shared();
   if matches!(shared.status, Status::Off | Status::WrongId | Status::SignedIn) {
      return;
   }
   shared.generation += 1;
   shared.status = Status::Waiting;
   let (generation, client_id) = (shared.generation, shared.client_id.clone());
   drop(shared);
   let thread = std::thread::Builder::new()
      .name("phencord-spotify-login".to_owned())
      .spawn(move || {
         let tokens = sign_in::run(&client_id, || is_current(generation));
         finish(generation, &client_id, tokens);
      });
   if let Err(e) = thread {
      log::warn!("spotify player: could not start the login: {e}");
      self::shared().status = Status::Failed;
   }
}

fn is_current(generation: u64) -> bool {
   shared().generation == generation
}

fn finish(generation: u64, client_id: &str, tokens: anyhow::Result<Tokens>) {
   let mut shared = shared();
   if shared.generation != generation {
      return;
   }
   match tokens {
      Ok(tokens) => {
         log::info!("spotify player: signed in");
         save(client_id, &tokens, sign_in::SCOPES);
         shared.tokens = Some(tokens);
         sign_in::SCOPES.clone_into(&mut shared.scopes);
         shared.status = Status::SignedIn;
      },
      Err(e) => {
         log::info!("spotify player: could not sign in: {e:#}");
         shared.status = Status::Failed;
      },
   }
   drop(shared);
   library::reload();
   worker::redraw(true);
}

/// A token that is still valid, `None` if nobody is signed in. Can take a while,
/// so not on Discord's own thread.
fn token() -> Option<String> {
   let time = now_ms();
   let mut shared = shared();
   let tokens = shared.tokens.as_ref()?;
   if tokens.valid_until > time + TOO_SHORT_MS {
      return Some(tokens.access.clone());
   }
   if time < shared.retry_at {
      return None;
   }
   let (refresh, client_id, generation) =
      (tokens.refresh.clone(), shared.client_id.clone(), shared.generation);
   shared.retry_at = time + RETRY_MS;
   drop(shared);

   let answer = spotify::renew(&agent(), spotify::TOKENS, &client_id, &refresh);
   let mut shared = self::shared();
   if shared.generation != generation {
      return None;
   }
   match answer {
      Ok(tokens) => {
         save(&client_id, &tokens, &shared.scopes);
         let access = tokens.access.clone();
         shared.tokens = Some(tokens);
         shared.retry_at = 0;
         Some(access)
      },
      Err(Refused::SignInAgain) => {
         log::info!("spotify player: the login isn't valid anymore");
         shared.tokens = None;
         shared.status = Status::SignedOut;
         None
      },
      Err(Refused::Other(why)) => {
         log::info!("spotify player: no new token: {why}");
         None
      },
   }
}

/// Lets `library` use this login instead of the one from Discord.
pub(super) struct OwnLogin;

impl library::Access for OwnLogin {
   fn token(&mut self, _time: u64) -> Option<String> {
      token()
   }

   fn token_expired(&mut self, _time: u64) {
      if let Some(tokens) = &mut shared().tokens {
         tokens.valid_until = 0;
      }
   }
}
