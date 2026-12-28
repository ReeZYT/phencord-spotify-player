//! Downloads lyrics from LRCLIB, a free database that needs no account.
//! <https://lrclib.net/docs>
//!
//! Spotify has lyrics too, but no official way to get them. The unofficial one
//! needs the login cookie from the browser and is probably against the terms.

use std::{
   io::Read as _,
   time::Duration,
};

use serde_json::Value;

use super::{
   Lyrics,
   choice::{
      self,
      Entry,
   },
   lrc,
   lyricsfile,
};

const API: &str = "https://lrclib.net/api";
const USER_AGENT: &str = "spotify-lyrics-plugin/1.0";
const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_ANSWER_BYTES: u64 = 4 * 1024 * 1024;
const RETRY_MS: u64 = 30_000;
/// The same recording can have a longer or shorter ending. With more than this
/// it's most likely another one.
const MAX_DIFFERENCE_SECONDS: f64 = 8.0;

// What additions to a title mean, see `plain_title`.
const SAME_RECORDING: [&str; 8] = [
   "feat", "ft.", "with ", "from ", "remaster", "edition", "version", "edit",
];
const OTHER_RECORDING: [&str; 6] = [
   "live",
   "acoustic",
   "remix",
   "instrumental",
   "demo",
   "sped up",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Track {
   pub(super) title:   String,
   pub(super) artist:  String,
   pub(super) album:   String,
   pub(super) seconds: u64,
}

/// LRCLIB didn't answer, so it's worth trying again later.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Failed {
   pub(super) why:      String,
   pub(super) retry_ms: u64,
}

/// `Ok(None)` means there are no lyrics with times for this song.
pub(super) type Answer = Result<Option<Lyrics>, Failed>;

pub(super) fn find(track: &Track) -> Answer {
   find_at(API, track)
}

fn find_at(api: &str, track: &Track) -> Answer {
   let agent = ureq::AgentBuilder::new()
      .timeout(TIMEOUT)
      .user_agent(USER_AGENT)
      .build();
   let exact = agent
      .get(&format!("{api}/get"))
      .query("track_name", &track.title)
      .query("artist_name", &track.artist)
      .query("duration", &track.seconds.to_string());
   let exact = send(exact)?.unwrap_or_default();
   if exact["instrumental"] == true {
      return Ok(None);
   }

   // That's only one entry and it can be for another recording, so compare it
   // with others.
   let search = || {
      agent
         .get(&format!("{api}/search"))
         .query("track_name", plain_title(&track.title))
         .query("artist_name", first_artist(&track.artist))
   };
   let mut searches = vec![search()];
   if !track.album.is_empty() {
      // There are at most 20 results, so the right album may be missing.
      searches.push(search().query("album_name", plain_title(&track.album)));
   }
   let mut found = vec![exact];
   let mut problem = None;
   for search in searches {
      match send(search) {
         Ok(entries) => add_new(&mut found, entries, &track.title),
         Err(failed) => problem = Some(failed),
      }
   }

   let entries = found
      .iter()
      .filter_map(|entry| read(entry, track.seconds))
      .collect();
   match (choice::best(entries), problem) {
      (None, Some(failed)) => Err(failed),
      (lyrics, _) => Ok(lyrics),
   }
}

/// Adds the entries for this song that we don't have yet.
fn add_new(found: &mut Vec<Value>, entries: Option<Value>, title: &str) {
   let title_of = |title: &str| choice::letters_of(plain_title(title));
   let wanted = title_of(title);
   for entry in entries.iter().filter_map(Value::as_array).flatten() {
      let is_new = found.iter().all(|other| other["id"] != entry["id"]);
      if is_new && entry["trackName"].as_str().map(title_of).as_ref() == Some(&wanted) {
         found.push(entry.clone());
      }
   }
}

/// `None` if there are no times in it, or if the song has another length.
fn read(entry: &Value, seconds: u64) -> Option<Entry> {
   let difference = (entry["duration"].as_f64()? - seconds as f64).abs();
   if difference > MAX_DIFFERENCE_SECONDS {
      return None;
   }
   let with_words = entry["lyricsfile"]
      .as_str()
      .filter(|_| entry["hasWordSync"] == true)
      .and_then(lyricsfile::parse);
   Some(Entry {
      difference,
      has_words: with_words.is_some(),
      lyrics: with_words.or_else(|| lrc::parse(entry["syncedLyrics"].as_str()?))?,
   })
}

/// `None` if LRCLIB doesn't know the song.
fn send(request: ureq::Request) -> Result<Option<Value>, Failed> {
   let failed = |why: String, retry_ms| Failed { why, retry_ms };
   match request.call() {
      Ok(answer) => {
         serde_json::from_reader(answer.into_reader().take(MAX_ANSWER_BYTES))
            .map(Some)
            .map_err(|e| failed(e.to_string(), RETRY_MS))
      },
      Err(ureq::Error::Status(404, _)) => Ok(None),
      Err(ureq::Error::Status(status, answer)) => {
         let seconds: Option<u64> = answer.header("Retry-After").and_then(|s| s.parse().ok());
         let retry_ms = seconds.map_or(0, |s| s.saturating_mul(1_000)).max(RETRY_MS);
         Err(failed(format!("status {status}"), retry_ms))
      },
      Err(ureq::Error::Transport(e)) => Err(failed(e.kind().to_string(), RETRY_MS)),
   }
}

/// Without additions like `(feat. Somebody)` or ` - Remastered 2011`. Others
/// stay, a live version for example has other times.
fn plain_title(title: &str) -> &str {
   let additions = [" (", " [", " - "]
      .iter()
      .filter_map(|start| title.find(start));
   let Some(end) = additions.min().filter(|&end| end > 0) else {
      return title;
   };
   let addition = title[end..].to_lowercase();
   let is_same_recording = SAME_RECORDING.iter().any(|word| addition.contains(word))
      && !OTHER_RECORDING.iter().any(|word| addition.contains(word));
   if is_same_recording {
      &title[..end]
   } else {
      title
   }
}

fn first_artist(artists: &str) -> &str {
   artists.split(", ").next().unwrap_or(artists)
}

#[cfg(test)]
#[path = "lrclib_tests.rs"]
mod tests;
