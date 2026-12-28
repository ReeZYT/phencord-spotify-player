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
   lrc,
   lyricsfile,
};

const API: &str = "https://lrclib.net/api";
const USER_AGENT: &str = "spotify-lyrics-plugin/1.0";
const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_ANSWER_BYTES: u64 = 4 * 1024 * 1024;
const RETRY_MS: u64 = 30_000;
/// Other versions of a song have other times, so the length has to match.
const MAX_DIFFERENCE_SECONDS: f64 = 2.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Track {
   pub(super) title:   String,
   pub(super) artist:  String,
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
   if let Some(lyrics) = with_words(&exact) {
      return Ok(Some(lyrics));
   }

   // Someone else may have added a version with a time for every word, or it's
   // only there under a slightly different name.
   let similar = agent
      .get(&format!("{api}/search"))
      .query("track_name", plain_title(&track.title))
      .query("artist_name", first_artist(&track.artist));
   let lyrics = with_lines(&exact);
   match send(similar) {
      Ok(entries) => {
         let entries = same_length(&entries.unwrap_or_default(), track.seconds);
         Ok(entries
            .iter()
            .find_map(with_words)
            .or(lyrics)
            .or_else(|| entries.iter().find_map(with_lines)))
      },
      Err(_) if lyrics.is_some() => Ok(lyrics),
      Err(failed) => Err(failed),
   }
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

/// Lyrics with a time for every word, only a few songs have them.
fn with_words(entry: &Value) -> Option<Lyrics> {
   let file = entry["lyricsfile"]
      .as_str()
      .filter(|_| entry["hasWordSync"] == true)?;
   lyricsfile::parse(file)
}

/// Lyrics with a time for every line.
fn with_lines(entry: &Value) -> Option<Lyrics> {
   lrc::parse(entry["syncedLyrics"].as_str()?)
}

/// The entries that are as long as our song, the closest one first.
fn same_length(entries: &Value, seconds: u64) -> Vec<Value> {
   let difference = |entry: &Value| {
      let duration = entry["duration"].as_f64().unwrap_or(f64::INFINITY);
      (duration - seconds as f64).abs()
   };
   let mut entries = entries.as_array().cloned().unwrap_or_default();
   entries.retain(|entry| difference(entry) <= MAX_DIFFERENCE_SECONDS);
   entries.sort_by(|a, b| difference(a).total_cmp(&difference(b)));
   entries
}

/// Without additions like `(feat. Somebody)` or ` - Remastered 2011`.
fn plain_title(title: &str) -> &str {
   let end = [" (", " [", " - "]
      .iter()
      .filter_map(|addition| title.find(addition))
      .min()
      .unwrap_or(title.len());
   match title[..end].trim() {
      "" => title,
      plain => plain,
   }
}

fn first_artist(artists: &str) -> &str {
   artists.split(", ").next().unwrap_or(artists)
}

#[cfg(test)]
#[path = "lrclib_tests.rs"]
mod tests;
