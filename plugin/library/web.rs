//! Requests to Spotify's web API, with the account that is linked to Discord.

use std::{
   io::Read as _,
   time::Duration,
};

use serde_json::{
   Value,
   json,
};

use super::{
   super::{
      source::{
         Login,
         agent,
         now_ms,
      },
      text::plain,
   },
   Filter,
   Found,
   Item,
   Kind,
   List,
   PAGE,
   Play,
   Track,
   Tracks,
   answers,
};

const API: &str = "https://api.spotify.com/v1";
const MAX_ANSWER_BYTES: u64 = 4 * 1024 * 1024;
/// More playlists than this are probably never needed, 50 per request.
const MAX_PLAYLIST_PAGES: usize = 6;
/// The most that Spotify allows every app.
const SEARCH_LIMIT: &str = "10";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Problem {
   /// Discord isn't logged in yet, or no account is linked.
   NoAccess,
   /// Discord never asked for the permission that this needs.
   NotAllowed,
   PremiumRequired,
   NotFound,
   /// Spotify wants to be left alone for this long.
   TooManyRequests(Duration),
   Failed(String),
}

impl Problem {
   /// What the big player says about it.
   pub(super) fn text(&self) -> &'static str {
      match self {
         Self::NoAccess => "No access to Spotify. Link it to Discord under User Settings > Connections",
         Self::NotAllowed => "Spotify doesn't let Discord see this. It works after signing in",
         Self::PremiumRequired => "Spotify only allows this with Premium",
         Self::NotFound => "Spotify can't find this",
         Self::TooManyRequests(_) => "Too many requests, try again in a minute",
         Self::Failed(_) => "Spotify didn't answer, try again",
      }
   }
}

/// If Spotify doesn't say how long to wait.
const PAUSE: Duration = Duration::from_mins(1);

/// Where the token comes from.
pub(in super::super) trait Access {
   fn token(&mut self, time: u64) -> Option<String>;
   /// Spotify doesn't take the last one anymore.
   fn token_expired(&mut self, time: u64);
}

impl Access for Login {
   fn token(&mut self, time: u64) -> Option<String> {
      self.token(time)
   }

   fn token_expired(&mut self, time: u64) {
      self.token_expired(time);
   }
}

pub(super) struct Web {
   api:              String,
   pub(super) agent: ureq::Agent,
   login:            Box<dyn Access + Send>,
}

impl Web {
   pub(super) fn new(login: impl Access + Send + 'static) -> Self {
      Self::with(API, login)
   }

   pub(super) fn with(api: &str, login: impl Access + Send + 'static) -> Self {
      Self {
         api: api.to_owned(),
         agent: agent(),
         login: Box::new(login),
      }
   }

   pub(super) fn get(&mut self, path: &str, query: &[(&str, &str)]) -> Result<Value, Problem> {
      self.request("GET", path, query, None)
   }

   pub(super) fn request(
      &mut self,
      method: &str,
      path: &str,
      query: &[(&str, &str)],
      body: Option<&Value>,
   ) -> Result<Value, Problem> {
      let body = body.map(|body| ("application/json", body.to_string()));
      self.send(method, path, query, body.as_ref().map(|(kind, body)| (*kind, body.as_str())))
   }

   /// `body` starts with what kind of data it is.
   pub(super) fn send(
      &mut self,
      method: &str,
      path: &str,
      query: &[(&str, &str)],
      body: Option<(&str, &str)>,
   ) -> Result<Value, Problem> {
      let mut has_new_token = false;
      loop {
         let token = self.login.token(now_ms()).ok_or(Problem::NoAccess)?;
         let mut request = self
            .agent
            .request(method, &format!("{}{path}", self.api))
            .set("Authorization", &format!("Bearer {token}"));
         for (name, value) in query {
            request = request.query(name, value);
         }
         let answer = match body {
            Some((kind, body)) => request.set("Content-Type", kind).send_string(body),
            None if method == "GET" => request.call(),
            // Spotify insists on the length, even if there is nothing.
            None => request.send_bytes(&[]),
         };
         return match answer {
            Ok(answer) => read(answer),
            // Tokens only last an hour.
            Err(ureq::Error::Status(401, _)) if !has_new_token => {
               // In the past, so that it asks for a new one right away.
               self.login.token_expired(0);
               has_new_token = true;
               continue;
            },
            Err(e) => Err(problem(e)),
         };
      }
   }

   pub(super) fn playlists(&mut self) -> Result<Vec<List>, Problem> {
      self.playlists_at("/me/playlists")
   }

   /// Only the ones on your profile, Spotify shows those to every app.
   pub(super) fn public_playlists(&mut self) -> Result<Vec<List>, Problem> {
      let id = self.my_id()?;
      self.playlists_at(&format!("/users/{id}/playlists"))
   }

   fn my_id(&mut self) -> Result<String, Problem> {
      Ok(self.profile()?.id)
   }

   fn playlists_at(&mut self, path: &str) -> Result<Vec<List>, Problem> {
      let mut lists = Vec::new();
      let mut offset = 0;
      for _ in 0..MAX_PLAYLIST_PAGES {
         let page = self.page(path, offset)?;
         lists.extend(answers::playlists(&page));
         let Some(next) = answers::next(&page) else {
            break;
         };
         offset = next;
      }
      Ok(lists)
   }

   pub(super) fn page(&mut self, path: &str, offset: u64) -> Result<Value, Problem> {
      self.get(path, &[
         ("limit", &PAGE.to_string()),
         ("offset", &offset.to_string()),
      ])
   }

   pub(super) fn tracks(&mut self, list: &List, offset: u64) -> Result<Tracks, Problem> {
      let page = match list.kind {
         Kind::Artist => return self.songs_of(list, offset),
         Kind::Liked => self.page("/me/tracks", offset),
         Kind::Album => self.page(&format!("/albums/{}/tracks", list.id), offset),
         Kind::Show => self.page(&format!("/shows/{}/episodes", list.id), offset),
         Kind::Radio => return Err(Problem::NotFound),
         Kind::Playlist => self.playlist_page(list, offset, PAGE, None),
      }?;
      Ok(answers::tracks(&page, list))
   }

   pub(super) fn search(&mut self, query: &str) -> Result<Found, Problem> {
      let asked = [
         ("q", query),
         ("type", "track,album,artist,playlist,show"),
         ("limit", SEARCH_LIMIT),
         ("best_match", "true"),
      ];
      // Spotify doesn't tell anybody about the last one, so it has to work without it too.
      let answer = match self.get("/search", &asked) {
         Err(Problem::Failed(_) | Problem::NotFound) => self.get("/search", &asked[..3]),
         answer => answer,
      }?;
      let mut found = answers::found(&answer);
      if found.best.is_none() {
         found.best = probably_best(query, &found);
      }
      // Ten songs aren't much, so get another ten.
      if answers::next(&answer["tracks"]).is_some() {
         let more = self.get("/search", &[
            ("q", query),
            ("type", "track"),
            ("limit", SEARCH_LIMIT),
            ("offset", SEARCH_LIMIT),
         ]);
         if let Ok(more) = more {
            let more = answers::found(&more);
            found.tracks.extend(more.tracks);
            found.next.retain(|(filter, _)| *filter != Filter::Songs);
            found.next.extend(more.next);
         }
      }
      Ok(found)
   }

   /// The next results of one kind.
   pub(super) fn search_more(&mut self, query: &str, filter: Filter, offset: u64) -> Result<Found, Problem> {
      let kind = match filter {
         Filter::All => return Err(Problem::NotFound),
         Filter::Songs => "track",
         Filter::Albums => "album",
         Filter::Artists => "artist",
         Filter::Playlists => "playlist",
         Filter::Podcasts => "show",
      };
      let answer = self.get("/search", &[
         ("q", query),
         ("type", kind),
         ("limit", SEARCH_LIMIT),
         ("offset", &offset.to_string()),
      ])?;
      Ok(answers::found(&answer))
   }

   pub(super) fn recommendations(&mut self, song: &Track, count: u64) -> Result<Vec<Track>, Problem> {
      let id = song.uri.strip_prefix("spotify:track:").ok_or(Problem::NotFound)?;
      let answer = self.get("/recommendations", &[("seed_tracks", id), ("limit", &count.to_string())])?;
      Ok(answers::recommendations(&answer))
   }

   /// Everything about this song.
   pub(super) fn track(&mut self, song: &Track) -> Result<Track, Problem> {
      let id = song.uri.strip_prefix("spotify:track:").ok_or(Problem::NotFound)?;
      let answer = self.get(&format!("/tracks/{id}"), &[])?;
      answers::track(&answer).ok_or(Problem::NotFound)
   }

   pub(super) fn songs_by(&mut self, artist: &str, offset: u64) -> Result<Vec<Track>, Problem> {
      let answer = self.get("/search", &[
         ("q", &format!("artist:\"{artist}\"")),
         ("type", "track"),
         ("limit", SEARCH_LIMIT),
         ("offset", &offset.to_string()),
      ])?;
      Ok(answers::found(&answer).tracks)
   }

   /// Plays the song after the current one.
   pub(super) fn queue(&mut self, song: &Track) -> Result<(), Problem> {
      self
         .request("POST", "/me/player/queue", &[("uri", &song.uri)], None)
         .map(|_| ())
   }

   /// `None` if nothing is active.
   pub(super) fn is_shuffled(&mut self) -> Option<bool> {
      self.get("/me/player", &[]).ok()?["shuffle_state"].as_bool()
   }

   /// Without a `device` it's the one that was used last.
   pub(super) fn play(&mut self, play: &Play, device: Option<&str>) -> Result<(), Problem> {
      let mut body = match (&play.context, play.tracks.first()) {
         (Some(context), None) => play.start.map_or_else(
            || json!({ "context_uri": context }),
            |start| json!({ "context_uri": context, "offset": { "position": start } }),
         ),
         (Some(context), Some(track)) => {
            json!({ "context_uri": context, "offset": { "uri": track } })
         },
         (None, _) => {
            json!({ "uris": play.tracks })
         },
      };
      if let Some(ms) = play.since.map(|since| now_ms().saturating_sub(since)).or(play.at_ms) {
         body["position_ms"] = ms.into();
      }
      let query: Vec<_> = device.map(|id| ("device_id", id)).into_iter().collect();
      self
         .request("PUT", "/me/player/play", &query, Some(&body))
         .map(|_| ())
   }
}

/// If Spotify doesn't tell what was meant: an artist or a playlist that is called exactly
/// like that, or the first song.
fn probably_best(query: &str, found: &Found) -> Option<Item> {
   let words = plain(query);
   let list = found.lists.iter().find(|list| plain(&list.name) == words && list.kind != Kind::Show);
   let song = || found.tracks.first().cloned().map(Item::Song);
   list.cloned().map(Item::List).or_else(song).or_else(|| found.lists.first().cloned().map(Item::List))
}

/// `null` if there is nothing to read, that's normal after `play`.
fn read(answer: ureq::Response) -> Result<Value, Problem> {
   let mut bytes = Vec::new();
   answer
      .into_reader()
      .take(MAX_ANSWER_BYTES)
      .read_to_end(&mut bytes)
      .map_err(|e| Problem::Failed(e.to_string()))?;
   Ok(serde_json::from_slice(&bytes).unwrap_or_default())
}

fn problem(error: ureq::Error) -> Problem {
   match error {
      ureq::Error::Status(401, _) => Problem::NoAccess,
      ureq::Error::Status(403, answer) => {
         let answer = read(answer).unwrap_or_default();
         log::info!("spotify player: Spotify refused it: {}", answer["error"]["message"]);
         if answer["error"]["reason"] == "PREMIUM_REQUIRED" {
            Problem::PremiumRequired
         } else {
            Problem::NotAllowed
         }
      },
      ureq::Error::Status(404 | 410, _) => Problem::NotFound,
      ureq::Error::Status(429, answer) => {
         let pause = answer.header("Retry-After").and_then(|seconds| seconds.trim().parse().ok());
         let pause = pause.map_or(PAUSE, Duration::from_secs);
         let answer = read(answer).unwrap_or_default();
         // There is one limit for many requests at once, and a longer one for all of them.
         log::info!("spotify player: too many requests, wait {} s ({})", pause.as_secs(), answer["error"]["reason"]);
         Problem::TooManyRequests(pause)
      },
      ureq::Error::Status(status, _) => Problem::Failed(format!("status {status}")),
      ureq::Error::Transport(e) => Problem::Failed(e.kind().to_string()),
   }
}
