//! Turns the answer of Spotify's web API into a [`Song`].
//! <https://developer.spotify.com/documentation/web-api/reference/get-information-about-the-users-current-playback>

use serde_json::Value;

use super::super::state::{
   Position,
   Repeat,
   Song,
};

/// The cover is shown at 48px, so this is enough even on high-DPI screens.
const COVER_SIZE: u64 = 96;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Playback {
   /// Without the cover, that has to be downloaded first.
   pub(super) song:      Song,
   pub(super) cover_url: Option<String>,
   pub(super) device:    Option<String>,
}

/// `at` is when Spotify answered, in ms since 1970. Returns `None` for ads and
/// everything else without a title.
pub(super) fn parse(answer: &Value, at: u64) -> Option<Playback> {
   let item = &answer["item"];
   let title = text(&item["name"]).filter(|title| !title.is_empty())?;
   let is_podcast = item["type"] == "episode";
   let (artist, album, images) = if is_podcast {
      (text(&item["show"]["name"]).unwrap_or_default(), String::new(), &item["images"])
   } else {
      let album = &item["album"];
      (artists(&item["artists"]), text(&album["name"]).unwrap_or_default(), &album["images"])
   };

   // Things that aren't possible right now are listed as `true` here.
   let is_allowed = |action: &str| answer["actions"]["disallows"][action] != true;
   let device = &answer["device"];
   let song = Song {
      title,
      artist,
      album,
      cover: None,
      lyrics: None,
      is_playing: answer["is_playing"] == true,
      duration_ms: item["duration_ms"].as_u64().unwrap_or(0),
      position: answer["progress_ms"].as_u64().map(|ms| Position { ms, at }),
      shuffle: answer["shuffle_state"]
         .as_bool()
         .filter(|_| is_allowed("toggling_shuffle")),
      repeat: repeat(&answer["repeat_state"])
         .filter(|_| is_allowed("toggling_repeat_context") && is_allowed("toggling_repeat_track")),
      volume: volume(device),
      can_seek: is_allowed("seeking"),
      can_control: true,
      link: text(&item["uri"]),
      context: text(&answer["context"]["uri"]),
      device: text(&device["name"]),
      ..Song::default()
   };
   Some(Playback {
      song,
      cover_url: cover_url(images),
      device: text(&device["name"]),
   })
}

pub(in super::super) fn text(value: &Value) -> Option<String> {
   value.as_str().map(str::to_owned)
}

pub(in super::super) fn artists(list: &Value) -> String {
   let names: Vec<&str> = list
      .as_array()
      .into_iter()
      .flatten()
      .filter_map(|artist| artist["name"].as_str())
      .collect();
   names.join(", ")
}

fn repeat(state: &Value) -> Option<Repeat> {
   match state.as_str()? {
      "off" => Some(Repeat::Off),
      "context" => Some(Repeat::All),
      "track" => Some(Repeat::One),
      _ => None,
   }
}

/// `None` for devices whose volume can't be changed, iPhones for example.
fn volume(device: &Value) -> Option<u8> {
   let percent = device["volume_percent"].as_u64()?.min(100);
   (device["supports_volume"] != false).then_some(percent as u8)
}

/// The smallest image that's still sharp.
pub(in super::super) fn cover_url(images: &Value) -> Option<String> {
   let images = images.as_array()?;
   let width = |image: &&Value| image["width"].as_u64().unwrap_or(0);
   images
      .iter()
      .filter(|image| width(image) >= COVER_SIZE)
      .min_by_key(width)
      .or_else(|| images.first())
      .and_then(|image| text(&image["url"]))
      .filter(|url| url.starts_with("https://"))
}

#[cfg(test)]
pub(super) mod tests {
   use serde_json::json;

   use super::*;

   /// Shortened answer for a song that plays on a phone.
   pub(in super::super) fn answer() -> Value {
      json!({
         "device": { "name": "iPhone", "type": "Smartphone", "is_active": true, "volume_percent": 65 },
         "shuffle_state": true,
         "repeat_state": "context",
         "progress_ms": 86_000,
         "context": { "type": "playlist", "uri": "spotify:playlist:1" },
         "is_playing": true,
         "currently_playing_type": "track",
         "actions": { "disallows": { "resuming": true } },
         "item": {
            "type": "track",
            "name": "Late Train Home",
            "uri": "spotify:track:1",
            "duration_ms": 222_000,
            "artists": [{ "name": "The Paper Lanterns" }, { "name": "Somebody" }],
            "album": { "name": "Maps of Nowhere", "images": [] },
         },
      })
   }

   #[test]
   fn reads_a_song() {
      let playback = parse(&answer(), 5).unwrap();
      assert_eq!(playback.song, Song {
         title:       "Late Train Home".to_owned(),
         artist:      "The Paper Lanterns, Somebody".to_owned(),
         album:       "Maps of Nowhere".to_owned(),
         cover:       None,
         lyrics:      None,
         is_playing:  true,
         duration_ms: 222_000,
         position:    Some(Position { ms: 86_000, at: 5 }),
         speed:       None,
         shuffle:     Some(true),
         is_smart:    false,
         repeat:      Some(Repeat::All),
         volume:      Some(65),
         can_seek:    true,
         can_control: true,
         is_idle:     false,
         can_move:    false,
         is_elsewhere: false,
         link:        Some("spotify:track:1".to_owned()),
         context:     Some("spotify:playlist:1".to_owned()),
         device:      Some("iPhone".to_owned()),
         quality:     None,
      });
      assert_eq!((playback.cover_url, playback.device.as_deref()), (None, Some("iPhone")));
   }

   #[test]
   fn reads_a_podcast() {
      let mut answer = answer();
      answer["item"] = json!({
         "type": "episode",
         "name": "Episode 12",
         "duration_ms": 3_600_000,
         "show": { "name": "Some Podcast" },
         "images": [{ "url": "https://i.scdn.co/image/1", "width": 640 }],
      });
      let playback = parse(&answer, 0).unwrap();
      assert_eq!(playback.song.artist, "Some Podcast");
      assert_eq!(playback.song.album, "");
      assert_eq!(playback.cover_url.as_deref(), Some("https://i.scdn.co/image/1"));
   }

   #[test]
   fn ads_have_no_song() {
      let mut answer = answer();
      answer["item"] = Value::Null;
      assert_eq!(parse(&answer, 0), None);
      assert_eq!(parse(&json!({}), 0), None);
   }

   #[test]
   fn hides_what_is_not_possible() {
      let mut answer = answer();
      answer["actions"]["disallows"] = json!({
         "toggling_shuffle": true,
         "toggling_repeat_track": true,
         "seeking": true,
      });
      let song = parse(&answer, 0).unwrap().song;
      assert_eq!((song.shuffle, song.repeat, song.can_seek), (None, None, false));
   }

   #[test]
   fn some_devices_have_a_fixed_volume() {
      let mut answer = answer();
      answer["device"]["supports_volume"] = json!(true);
      assert_eq!(parse(&answer, 0).unwrap().song.volume, Some(65));
      answer["device"]["supports_volume"] = json!(false);
      assert_eq!(parse(&answer, 0).unwrap().song.volume, None);
      answer["device"] = json!({ "name": "TV", "volume_percent": null });
      assert_eq!(parse(&answer, 0).unwrap().song.volume, None);
   }

   #[test]
   fn takes_the_smallest_sharp_cover() {
      let image = |width| json!({ "url": format!("https://i.scdn.co/{width}"), "width": width });
      let url = |images: Value| cover_url(&images);
      assert_eq!(
         url(json!([image(640), image(300), image(64)])).as_deref(),
         Some("https://i.scdn.co/300")
      );
      assert_eq!(url(json!([image(64)])).as_deref(), Some("https://i.scdn.co/64"));
      assert_eq!(url(json!([{ "url": "http://example.com/1", "width": 300 }])), None);
      assert_eq!(url(json!([])), None);
   }
}
