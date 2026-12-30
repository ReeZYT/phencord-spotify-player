//! The song in your own Discord status.
//!
//! Discord notices right away when the song changes on any device and tells all
//! of your clients. That's how the player knows when to ask Spotify again, and
//! if that doesn't work it can at least show what's in the status.

use std::sync::{
   Mutex,
   PoisonError,
};

use serde_json::Value;

use super::{
   super::state::{
      Position,
      Song,
   },
   now_ms,
   playback::Playback,
};

const LISTENING: u64 = 2;

#[derive(Clone, Debug, Default)]
pub(super) struct Status {
   /// Goes up with every change.
   pub(super) revision: u64,
   pub(super) playback: Option<Playback>,
}

static STATUS: Mutex<Status> = Mutex::new(Status {
   revision: 0,
   playback: None,
});

pub(super) fn current() -> Status {
   STATUS.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Lets the player ask Spotify again, as if the song had changed.
pub(super) fn look_again() {
   STATUS.lock().unwrap_or_else(PoisonError::into_inner).revision += 1;
}

/// Who the song is by, if it's the one in the status.
pub(super) fn artist_of(song: &Song) -> Option<String> {
   let status = current().playback?.song;
   (status.title == song.title).then_some(status.artist)
}

/// Call this with every event from Discord. Returns whether the song changed.
pub(in super::super) fn on_event(event: &str, data: &Value) -> bool {
   let sessions = match event {
      "SESSIONS_REPLACE" => data,
      "READY" => &data["sessions"],
      _ => return false,
   };
   let Some(sessions) = sessions.as_array() else {
      return false;
   };
   let new = sessions
      .iter()
      .filter_map(|session| session["activities"].as_array())
      .flatten()
      .find_map(|activity| parse(activity, now_ms()));

   let mut status = STATUS.lock().unwrap_or_else(PoisonError::into_inner);
   let has_changed = match (&status.playback, &new) {
      (Some(old), Some(new)) => !is_same(&old.song, &new.song),
      (old, new) => old.is_some() != new.is_some(),
   };
   if has_changed {
      status.revision += 1;
      status.playback = new;
   }
   has_changed
}

/// The status is sent again for all kinds of reasons, only a new song or a jump
/// in it matters.
fn is_same(old: &Song, new: &Song) -> bool {
   let start = |song: &Song| song.position.map_or(0, |p| p.at.saturating_sub(p.ms));
   old.title == new.title && old.artist == new.artist && start(old).abs_diff(start(new)) < 1_500
}

fn parse(activity: &Value, time: u64) -> Option<Playback> {
   if activity["type"].as_u64() != Some(LISTENING) || activity["name"] != "Spotify" {
      return None;
   }
   let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
   let timestamps = &activity["timestamps"];
   let start = timestamps["start"].as_u64()?;
   let song = Song {
      title: activity["details"].as_str()?.to_owned(),
      artist: text(&activity["state"]).replace("; ", ", "),
      album: text(&activity["assets"]["large_text"]),
      is_playing: true,
      duration_ms: timestamps["end"].as_u64().unwrap_or(start).saturating_sub(start),
      position: Some(Position {
         ms: time.saturating_sub(start),
         at: time,
      }),
      ..Song::default()
   };
   // Looks like "spotify:ab67616d0000b273..."
   let image = activity["assets"]["large_image"].as_str();
   Some(Playback {
      song,
      cover_url: image
         .and_then(|image| image.strip_prefix("spotify:"))
         .map(|id| format!("https://i.scdn.co/image/{id}")),
      device: None,
   })
}

/// What somebody listens to on Spotify, with the address of its cover. `None` if
/// this activity is something else.
pub(in super::super) fn listening(activity: &Value, time: u64) -> Option<(Song, Option<String>)> {
   let Playback { mut song, cover_url, .. } = parse(activity, time)?;
   song.link = activity["sync_id"].as_str().map(|id| format!("spotify:track:{id}"));
   Some((song, cover_url))
}

#[cfg(test)]
mod tests {
   use serde_json::json;

   use super::*;

   fn sessions(title: &str, start: u64) -> Value {
      json!([
         { "session_id": "1", "status": "online", "activities": [] },
         { "session_id": "all", "status": "online", "activities": [
            { "type": 4, "name": "Custom Status", "state": "hi" },
            {
               "type": 2,
               "name": "Spotify",
               "details": title,
               "state": "The Paper Lanterns; Somebody",
               "sync_id": "4cOdK2wGLETKBW3PvgPWqT",
               "timestamps": { "start": start, "end": start + 222_000 },
               "assets": { "large_image": "spotify:ab67", "large_text": "Maps of Nowhere" },
            },
         ]},
      ])
   }

   #[test]
   fn reads_the_song() {
      let activity = &sessions("Late Train Home", 1_000)[1]["activities"][1];
      let playback = parse(activity, 87_000).unwrap();
      assert_eq!(playback.cover_url.as_deref(), Some("https://i.scdn.co/image/ab67"));
      let song = playback.song;
      assert_eq!(song.title, "Late Train Home");
      assert_eq!(song.artist, "The Paper Lanterns, Somebody");
      assert_eq!(song.album, "Maps of Nowhere");
      assert_eq!(song.duration_ms, 222_000);
      assert_eq!(song.position, Some(Position { ms: 86_000, at: 87_000 }));
      assert!(song.is_playing && !song.can_control);
   }

   #[test]
   fn only_reports_changes() {
      let start = now_ms() - 5_000;
      assert!(on_event("SESSIONS_REPLACE", &sessions("One", start)));
      assert!(!on_event("SESSIONS_REPLACE", &sessions("One", start + 300)));
      assert!(!on_event("MESSAGE_CREATE", &json!({})));
      assert!(on_event("SESSIONS_REPLACE", &sessions("One", start - 60_000)), "jumped ahead");
      assert!(on_event("READY", &json!({ "sessions": sessions("Two", start) })));
      assert_eq!(current().playback.unwrap().song.title, "Two");
      let song = |title: &str| Song {
         title: title.to_owned(),
         ..Song::default()
      };
      assert_eq!(artist_of(&song("Two")).as_deref(), Some("The Paper Lanterns, Somebody"));
      assert_eq!(artist_of(&song("One")), None);
      assert!(on_event("SESSIONS_REPLACE", &json!([])));
      assert!(current().playback.is_none());
   }
}
