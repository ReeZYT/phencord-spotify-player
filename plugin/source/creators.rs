//! Soloist doesn't always say who a song is by. Then this asks Spotify's web
//! API.

use std::io::Read as _;

use serde_json::Value;

use super::{
   login::Login,
   playback::artists,
};

const TRACKS: &str = "https://api.spotify.com/v1/tracks";
const MAX_BYTES: u64 = 1024 * 1024;
const RETRY_MS: u64 = 30_000;

/// Remembers the last answer, so it only asks once per song.
pub(super) struct Creators {
   api:      String,
   login:    Login,
   link:     String,
   /// `None` if that failed.
   names:    Option<String>,
   retry_at: u64,
}

impl Creators {
   pub(super) fn new() -> Self {
      Self::with(TRACKS, Login::default())
   }

   fn with(api: &str, login: Login) -> Self {
      Self {
         api: api.to_owned(),
         login,
         link: String::new(),
         names: None,
         retry_at: 0,
      }
   }

   /// The artists of a link like `spotify:track:...`.
   pub(super) fn get(&mut self, agent: &ureq::Agent, link: &str, time: u64) -> Option<String> {
      let is_done = self.link == link && (self.names.is_some() || time < self.retry_at);
      if !is_done {
         link.clone_into(&mut self.link);
         self.names = self.ask(agent, link, time);
         self.retry_at = time + RETRY_MS;
      }
      self.names.clone()
   }

   fn ask(&mut self, agent: &ureq::Agent, link: &str, time: u64) -> Option<String> {
      let id = link.strip_prefix("spotify:track:")?;
      let token = self.login.token(time)?;
      let answer = agent
         .get(&format!("{}/{id}", self.api))
         .set("Authorization", &format!("Bearer {token}"))
         .call();
      match answer {
         Ok(answer) => {
            let track: Value =
               serde_json::from_reader(answer.into_reader().take(MAX_BYTES)).ok()?;
            Some(artists(&track["artists"])).filter(|names| !names.is_empty())
         },
         Err(e) => {
            if matches!(e, ureq::Error::Status(401, _)) {
               self.login.token_expired(time);
            }
            log::info!("spotify player: could not ask who the song is by: {}", e.kind());
            None
         },
      }
   }
}

#[cfg(test)]
mod tests {
   use std::{
      io::Write as _,
      net::TcpListener,
   };

   use super::*;

   #[test]
   fn asks_once_per_song() {
      let listener = TcpListener::bind("127.0.0.1:0").unwrap();
      let url = format!("http://{}", listener.local_addr().unwrap());
      let request = std::thread::spawn(move || {
         let (mut stream, _) = listener.accept().unwrap();
         let mut request = [0; 1024];
         let length = stream.read(&mut request).unwrap();
         let body = r#"{"artists":[{"name":"One"},{"name":"Two"}]}"#;
         write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
         String::from_utf8_lossy(&request[..length]).into_owned()
      });
      let mut creators = Creators::with(&url, Login::with_token("abc"));
      let agent = super::super::agent();
      // The server only answers once.
      for time in [0, RETRY_MS * 2] {
         let names = creators.get(&agent, "spotify:track:7", time);
         assert_eq!(names.as_deref(), Some("One, Two"));
      }
      assert!(request.join().unwrap().starts_with("GET /7 "));
      assert_eq!(creators.get(&agent, "spotify:episode:7", 0), None);
   }
}
