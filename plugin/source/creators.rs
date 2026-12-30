//! Soloist doesn't always say who a song is by. Then this asks Spotify's web
//! API.

use std::io::Read as _;

use serde_json::Value;

use super::{
   super::{
      account::OwnLogin,
      library::Access,
   },
   login::Login,
   playback::artists,
};

const TRACKS: &str = "https://api.spotify.com/v1/tracks";
const MAX_BYTES: u64 = 1024 * 1024;
const RETRY_MS: u64 = 30_000;

/// Remembers the last answer, so it only asks once per song.
pub(super) struct Creators {
   api:      String,
   /// The first one that gets an answer counts.
   logins:   Vec<Box<dyn Access + Send>>,
   link:     String,
   /// `None` if nobody could tell us yet.
   names:    Option<String>,
   retry_at: u64,
}

impl Creators {
   pub(super) fn new() -> Self {
      Self::with(TRACKS, vec![Box::new(Login::default()), Box::new(OwnLogin)])
   }

   fn with(api: &str, logins: Vec<Box<dyn Access + Send>>) -> Self {
      Self {
         api: api.to_owned(),
         logins,
         link: String::new(),
         names: None,
         retry_at: 0,
      }
   }

   /// The artists of a link like `spotify:track:...`. `known` looks for them in what
   /// we already have, without asking Spotify.
   pub(super) fn get(
      &mut self,
      agent: &ureq::Agent,
      link: &str,
      known: impl FnOnce() -> Option<String>,
      time: u64,
   ) -> Option<String> {
      if self.link != link {
         link.clone_into(&mut self.link);
         self.names = None;
         self.retry_at = 0;
      }
      if self.names.is_none() {
         self.names = known().filter(|names| !names.is_empty());
      }
      if self.names.is_none() && time >= self.retry_at {
         self.names = self.ask(agent, link, time);
         self.retry_at = time + RETRY_MS;
      }
      self.names.clone()
   }

   fn ask(&mut self, agent: &ureq::Agent, link: &str, time: u64) -> Option<String> {
      let id = link.strip_prefix("spotify:track:")?;
      let url = format!("{}/{id}", self.api);
      self.logins.iter_mut().find_map(|login| ask_with(login.as_mut(), agent, &url, time))
   }
}

fn ask_with(login: &mut dyn Access, agent: &ureq::Agent, url: &str, time: u64) -> Option<String> {
   let token = login.token(time)?;
   let answer = agent.get(url).set("Authorization", &format!("Bearer {token}")).call();
   match answer {
      Ok(answer) => {
         let track: Value = serde_json::from_reader(answer.into_reader().take(MAX_BYTES)).ok()?;
         Some(artists(&track["artists"])).filter(|names| !names.is_empty())
      },
      Err(e) => {
         let why = match e {
            ureq::Error::Status(status, _) => format!("status {status}"),
            ureq::Error::Transport(e) => e.kind().to_string(),
         };
         if why == "status 401" {
            login.token_expired(time);
         }
         log::info!("spotify player: could not ask who the song is by: {why}");
         None
      },
   }
}

#[cfg(test)]
mod tests {
   use std::{
      io::Write as _,
      net::TcpListener,
   };

   use super::*;

   /// Answers one request after the other, and returns what was asked for.
   fn server(answers: Vec<(u16, &'static str)>) -> (String, std::thread::JoinHandle<Vec<String>>) {
      let listener = TcpListener::bind("127.0.0.1:0").unwrap();
      let url = format!("http://{}", listener.local_addr().unwrap());
      let answer = move |(status, body): (u16, &str)| {
         let (mut stream, _) = listener.accept().unwrap();
         let mut request = [0; 1024];
         let length = stream.read(&mut request).unwrap();
         let length_of_body = body.len();
         write!(
            stream,
            "HTTP/1.1 {status} X\r\nConnection: close\r\nContent-Length: {length_of_body}\r\n\r\n{body}"
         )
         .unwrap();
         String::from_utf8_lossy(&request[..length]).into_owned()
      };
      (url, std::thread::spawn(move || answers.into_iter().map(answer).collect()))
   }

   fn login(token: &str) -> Box<dyn Access + Send> {
      Box::new(Login::with_token(token))
   }

   const TWO: &str = r#"{"artists":[{"name":"One"},{"name":"Two"}]}"#;

   #[test]
   fn asks_once_per_song() {
      // The server only answers once.
      let (url, requests) = server(vec![(200, TWO)]);
      let mut creators = Creators::with(&url, vec![login("abc")]);
      let agent = super::super::agent();
      for time in [0, RETRY_MS * 2] {
         let names = creators.get(&agent, "spotify:track:7", || None, time);
         assert_eq!(names.as_deref(), Some("One, Two"));
      }
      assert!(requests.join().unwrap()[0].starts_with("GET /7 "));
      assert_eq!(creators.get(&agent, "spotify:episode:7", || None, 0), None);
   }

   #[test]
   fn tries_the_other_login() {
      let (url, requests) = server(vec![(429, ""), (200, TWO)]);
      let mut creators = Creators::with(&url, vec![login("abc"), login("own")]);
      let names = creators.get(&super::super::agent(), "spotify:track:7", || None, 0);
      assert_eq!(names.as_deref(), Some("One, Two"));
      assert!(requests.join().unwrap()[1].contains("Bearer own"));
   }

   #[test]
   fn takes_what_is_known_even_after_spotify_failed() {
      let (url, requests) = server(vec![(500, "")]);
      let mut creators = Creators::with(&url, vec![login("abc")]);
      let agent = super::super::agent();
      let link = "spotify:track:7";
      assert_eq!(creators.get(&agent, link, || None, 0), None);
      requests.join().unwrap();
      // The status in Discord often arrives a bit later than the song.
      let known = || Some("Dido".to_owned());
      assert_eq!(creators.get(&agent, link, known, 1_000).as_deref(), Some("Dido"));
      assert_eq!(creators.get(&agent, link, || None, 2_000).as_deref(), Some("Dido"));
   }
}
