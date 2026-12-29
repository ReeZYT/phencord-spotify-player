//! What Soloist and we tell each other, all of it is JSON.
//! <https://developer.spotify.com/documentation/soloist/reference/websocket-api>

use serde_json::{
   Value,
   json,
};

use super::super::{
   state::{
      Position,
      Repeat,
      Song,
   },
   worker::Command,
};

/// When the position was right.
pub(super) const TIME: &str = "timestamp_ms";
/// If Soloist's clock is further off than this, we don't trust it.
const MAX_CLOCK_DIFFERENCE_MS: u64 = 10_000;

/// What Soloist is doing right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Live {
   /// Whether it's the device that Spotify plays on.
   pub(in super::super) is_active: bool,
   /// Without the cover, that has to be downloaded first.
   pub(in super::super) song:      Option<Song>,
   pub(in super::super) cover_url: Option<String>,
   /// Link of the playlist, album and so on.
   pub(super) context:             Option<String>,
   pub(super) volume:              Option<u8>,
   pub(in super::super) queue:     Queue,
}

/// What comes next and what was before.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Queue {
   pub(in super::super) upcoming: Vec<Queued>,
   /// The newest one is the last.
   pub(in super::super) previous: Vec<Queued>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Queued {
   pub(in super::super) song:      Song,
   pub(in super::super) cover_url: Option<String>,
   /// `queue`, `context` or `autoplay`.
   pub(in super::super) source:    String,
}

impl Queue {
   /// Reads a `queue_changed`.
   pub(super) fn parse(event: &Value) -> Self {
      let read = |entries: &Value| {
         let entries = entries.as_array().into_iter().flatten();
         let read = |entry: &Value| {
            Some(Queued {
               song:      about(&entry["item"])?,
               cover_url: cover_of(&entry["item"]),
               source:    text(&entry["source"]).unwrap_or_default(),
            })
         };
         entries.filter_map(read).collect()
      };
      Self {
         upcoming: read(&event["upcoming"]),
         previous: read(&event["previous"]),
      }
   }
}

impl Live {
   pub(super) const NOTHING: Self = Self {
      is_active: false,
      song:      None,
      cover_url: None,
      context:   None,
      volume:    None,
      queue:     Queue {
         upcoming: Vec::new(),
         previous: Vec::new(),
      },
   };

   /// Reads a `playback_state`. `time` is now in ms since 1970.
   pub(super) fn parse(state: &Value, time: u64) -> Self {
      let volume = state["volume"].as_u64().map(|percent| percent.min(100) as u8);
      Self {
         is_active: state["is_active"] == true,
         song: song(state, volume, time),
         cover_url: cover_of(&state["item"]),
         context: text(&state["context"]["uri"]),
         volume,
         queue: Queue::default(),
      }
   }

   pub(super) fn is_playing(&self) -> bool {
      self.song.as_ref().is_some_and(|song| song.is_playing)
   }
}

/// What the song is, but nothing about how it's played.
fn about(item: &Value) -> Option<Song> {
   let about = &item["decorations"];
   let title = name(item).filter(|title| !title.is_empty())?;
   let creators = about["creators"].as_array().into_iter().flatten();
   let artists: Vec<String> = creators.filter_map(name).collect();
   let parent = name(&about["parent"]["entity"]).unwrap_or_default();
   let link = text(&item["uri"]);
   let is_podcast = link.as_ref().is_some_and(|link| link.starts_with("spotify:episode:"));
   // A podcast has no artist, so its show goes there.
   let (artist, album) = if is_podcast {
      (parent, String::new())
   } else {
      (artists.join(", "), parent)
   };
   Some(Song {
      title,
      artist,
      album,
      duration_ms: about["playback"]["duration_ms"].as_u64().unwrap_or(0),
      link,
      ..Song::default()
   })
}

fn song(state: &Value, volume: Option<u8>, time: u64) -> Option<Song> {
   let actions = &state["available_actions"];
   let can = |action: &str| actions.is_null() || !actions[action].is_null();
   let options = &state["options"];
   Some(Song {
      is_playing: matches!(state["status"].as_str(), Some("playing" | "buffering")),
      position: position(&state["position"], time),
      speed: speed(&state["position"]),
      shuffle: options["shuffle"].as_bool().filter(|_| can("shuffle")),
      is_smart: options["modes"]["context_enhancement"] == "RECOMMENDATION",
      repeat: repeat(&options["repeat"]).filter(|_| can("set_repeat")),
      volume,
      can_seek: can("seek"),
      can_control: true,
      context: text(&state["context"]["uri"]),
      quality: quality(&state["audio_quality"]),
      ..about(&state["item"])?
   })
}

/// `Very high` or `Lossless, 24 bit` for example.
fn quality(quality: &Value) -> Option<String> {
   let tier = quality["tier"].as_str()?.to_lowercase().replace('_', " ");
   let mut letters = tier.chars();
   let first = letters.next()?.to_uppercase();
   let tier = format!("{first}{}", letters.as_str());
   Some(match quality["source_bit_depth"].as_u64().filter(|&bits| bits > 0) {
      Some(bits) => format!("{tier}, {bits} bit"),
      None => tier,
   })
}

pub(super) fn position(position: &Value, time: u64) -> Option<Position> {
   let ms = position["position_ms"].as_u64()?;
   let at = position[TIME]
      .as_u64()
      .filter(|at| at.abs_diff(time) < MAX_CLOCK_DIFFERENCE_MS)
      .unwrap_or(time);
   Some(Position { ms, at })
}

/// In per mille, `None` if Soloist doesn't say it.
pub(super) fn speed(position: &Value) -> Option<u32> {
   Some((position["speed"].as_f64()? * 1_000.0).round() as u32)
}

fn text(value: &Value) -> Option<String> {
   value.as_str().map(str::to_owned)
}

fn name(entity: &Value) -> Option<String> {
   text(&entity["decorations"]["identity"]["name"])
}

fn repeat(state: &Value) -> Option<Repeat> {
   match state.as_str()? {
      "off" => Some(Repeat::Off),
      "context" => Some(Repeat::All),
      "track" => Some(Repeat::One),
      _ => None,
   }
}

/// The normal size is sharp enough, any other one is better than nothing.
fn cover_of(item: &Value) -> Option<String> {
   let images = item["decorations"]["visual_identity"]["cover"].as_array()?;
   images
      .iter()
      .find(|image| image["size"] == "default")
      .or_else(|| images.first())
      .and_then(|image| text(&image["url"]))
      .filter(|url| url.starts_with("https://"))
}

pub(super) fn simple(command: &str) -> Value {
   json!({ "type": "command", "command": command })
}

pub(super) fn play_uri(uri: &str) -> Value {
   json!({ "type": "command", "command": "play", "uri": uri })
}

pub(super) fn add_to_queue(uri: &str) -> Value {
   json!({ "type": "command", "command": "add_to_queue", "uri": uri })
}

fn switch(command: &str, on: bool) -> Value {
   json!({ "type": "command", "command": command, "enabled": on })
}

/// What to send for a click, some need more than one message.
pub(super) fn messages_for(command: Command, is_playing: bool) -> Vec<Value> {
   match command {
      Command::Toggle => vec![simple(if is_playing { "pause" } else { "play" })],
      Command::Previous => vec![simple("skip_prev")],
      Command::Next => vec![simple("skip_next")],
      Command::Shuffle(on) => vec![switch("set_shuffle", on)],
      // The order matters, Spotify wants it like that.
      Command::Repeat(Repeat::One) => {
         vec![switch("set_repeat_context", false), switch("set_repeat_track", true)]
      },
      Command::Repeat(repeat) => {
         vec![
            switch("set_repeat_track", false),
            switch("set_repeat_context", repeat == Repeat::All),
         ]
      },
      Command::Seek(ms) => {
         vec![json!({ "type": "command", "command": "seek", "position_ms": ms })]
      },
      Command::Volume(percent) => {
         vec![json!({ "type": "command", "command": "set_volume", "volume": percent })]
      },
   }
}
