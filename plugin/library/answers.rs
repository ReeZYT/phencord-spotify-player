//! Reads the answers of Spotify's web API.
//!
//! Spotify renamed a few things in 2026 but not for every app, that's why some
//! fields are looked up under two names.

use serde_json::Value;

use super::{
   super::source::{
      artists,
      cover_url,
      text,
   },
   Device,
   DeviceKind,
   Episode,
   Filter,
   Found,
   Item,
   Kind,
   List,
   Track,
   Tracks,
};

fn items(page: &Value) -> impl Iterator<Item = &Value> {
   page["items"].as_array().into_iter().flatten()
}

/// Where the next page starts, `None` if this was the last one.
pub(super) fn next(page: &Value) -> Option<u64> {
   page["next"].as_str()?;
   Some(page["offset"].as_u64()? + page["limit"].as_u64()?)
}

/// Songs that were played, without the ones that are in there twice in a row.
pub(super) fn recent(answer: &Value) -> Vec<Track> {
   let mut tracks: Vec<_> = items(answer).filter_map(|entry| track(&entry["track"])).collect();
   tracks.dedup();
   tracks
}

/// Links of the lists that the songs were played from, each one only once.
pub(super) fn contexts(answer: &Value) -> Vec<String> {
   let mut links = Vec::new();
   for link in items(answer).filter_map(|entry| text(&entry["context"]["uri"])) {
      if !links.contains(&link) {
         links.push(link);
      }
   }
   links
}

pub(super) fn top_songs(page: &Value) -> Vec<Track> {
   items(page).filter_map(track).collect()
}

/// Albums with the day they came out.
pub(super) fn releases(page: &Value) -> Vec<(String, List)> {
   items(page).filter_map(|entry| Some((text(&entry["release_date"])?, album(entry)?))).collect()
}

pub(super) fn upcoming(answer: &Value) -> Vec<Track> {
   answer["queue"].as_array().into_iter().flatten().filter_map(track).collect()
}

pub(super) fn playlists(page: &Value) -> Vec<List> {
   items(page).filter_map(playlist).collect()
}

pub(super) fn playlist(playlist: &Value) -> Option<List> {
   Some(List {
      kind:      Kind::Playlist,
      id:        text(&playlist["id"])?,
      name:      text(&playlist["name"])?,
      by:        text(&playlist["owner"]["display_name"]).unwrap_or_default(),
      owner:     text(&playlist["owner"]["id"]).unwrap_or_default(),
      cover_url: cover_url(&playlist["images"]),
      count:     [&playlist["items"], &playlist["tracks"]].into_iter().find_map(|songs| songs["total"].as_u64()),
      version:   text(&playlist["snapshot_id"]).unwrap_or_default(),
      about:     readable(&text(&playlist["description"]).unwrap_or_default()),
      is_public: playlist["public"].as_bool(),
   })
}

/// Spotify writes these texts like on a web page, sometimes with links in them.
fn readable(text: &str) -> String {
   let mut plain = String::with_capacity(text.len());
   let mut is_tag = false;
   for (at, c) in text.char_indices() {
      match c {
         // Not every one of them is the start of a tag.
         '<' if text[at + 1..].starts_with(|next: char| next == '/' || next.is_ascii_alphabetic()) => is_tag = true,
         '>' if is_tag => is_tag = false,
         c if !is_tag => plain.push(c),
         _ => {},
      }
   }
   let signs = [
      ("&quot;", "\""),
      ("&#x27;", "'"),
      ("&#39;", "'"),
      ("&#x2F;", "/"),
      ("&lt;", "<"),
      ("&gt;", ">"),
      ("&amp;", "&"),
   ];
   signs.into_iter().fold(plain, |text, (code, sign)| text.replace(code, sign))
}

pub(super) fn album(album: &Value) -> Option<List> {
   Some(List {
      by: artists(&album["artists"]),
      cover_url: cover_url(&album["images"]),
      count: album["total_tracks"].as_u64(),
      // The year.
      about: album["release_date"].as_str().and_then(|date| date.get(..4)).unwrap_or_default().to_owned(),
      ..List::new(Kind::Album, text(&album["id"])?, text(&album["name"])?)
   })
}

pub(super) fn artist(artist: &Value) -> Option<List> {
   Some(List {
      cover_url: cover_url(&artist["images"]),
      ..List::new(Kind::Artist, text(&artist["id"])?, text(&artist["name"])?)
   })
}

/// Albums, or entries that each have one in them.
pub(super) fn albums(page: &Value) -> Vec<List> {
   let read = |entry: &Value| {
      album(if entry["album"].is_object() { &entry["album"] } else { entry })
   };
   items(page).filter_map(read).collect()
}

/// Podcasts, or entries that each have one in them.
pub(super) fn shows(page: &Value) -> Vec<List> {
   let read = |entry: &Value| show(if entry["show"].is_object() { &entry["show"] } else { entry });
   items(page).filter_map(read).collect()
}

fn show(show: &Value) -> Option<List> {
   Some(List {
      by: text(&show["publisher"]).unwrap_or_default(),
      cover_url: cover_url(&show["images"]),
      count: show["total_episodes"].as_u64(),
      ..List::new(Kind::Show, text(&show["id"])?, text(&show["name"])?)
   })
}

pub(super) fn followed(answer: &Value) -> Vec<List> {
   artists_of(&answer["artists"])
}

pub(super) fn artists_of(page: &Value) -> Vec<List> {
   items(page).filter_map(artist).collect()
}

/// Songs of `list`. The ones of an album or podcast don't say which one that is.
pub(super) fn tracks(page: &Value, list: &List) -> Tracks {
   let offset = page["offset"].as_u64().unwrap_or(0);
   let read = |(index, entry): (usize, &Value)| {
      let wrapped = [&entry["item"], &entry["track"]].into_iter().find(|item| item.is_object());
      let mut track = track(wrapped.unwrap_or(entry))?;
      track.added = text(&entry["added_at"]).unwrap_or_default();
      track.place = offset + index as u64;
      if list.kind == Kind::Album {
         track.album.clone_from(&list.name);
         track.cover_url.clone_from(&list.cover_url);
      }
      if list.kind == Kind::Show {
         track.artist.clone_from(&list.name);
         track.cover_url = track.cover_url.or_else(|| list.cover_url.clone());
      }
      Some(track)
   };
   Tracks {
      items: items(page).enumerate().filter_map(read).collect(),
      next: next(page),
      total: page["total"].as_u64(),
      ..Tracks::default()
   }
}

/// `None` for songs that were removed from Spotify and for files on a PC.
pub(super) fn track(item: &Value) -> Option<Track> {
   let album = &item["album"];
   let is_podcast = item["type"] == "episode";
   let uri = text(&item["uri"]).filter(|uri| !uri.starts_with("spotify:local:"))?;
   Some(Track {
      saved_as:    text(&item["linked_from"]["uri"]).unwrap_or_else(|| uri.clone()),
      uri,
      title:       text(&item["name"]).filter(|title| !title.is_empty())?,
      artist:      if is_podcast {
         text(&item["show"]["name"]).unwrap_or_default()
      } else {
         artists(&item["artists"])
      },
      album:       text(&album["name"]).unwrap_or_default(),
      album_id:    text(&album["id"]),
      duration_ms: item["duration_ms"].as_u64().unwrap_or(0),
      cover_url:   cover_url(if is_podcast { &item["images"] } else { &album["images"] }),
      episode:     is_podcast.then(|| {
         let heard = &item["resume_point"];
         Episode {
            released:    text(&item["release_date"]).unwrap_or_default(),
            heard_ms:    heard["resume_position_ms"].as_u64().unwrap_or(0),
            is_finished: heard["fully_played"] == true,
         }
      }),
      ..Track::default()
   })
}

pub(super) fn found(answer: &Value) -> Found {
   let artists = items(&answer["artists"]).filter_map(artist);
   let albums = items(&answer["albums"]).filter_map(album);
   // Spotify mixes `null` into the playlists sometimes.
   let playlists = items(&answer["playlists"]).filter_map(playlist);
   let pages = [
      (Filter::Songs, "tracks"),
      (Filter::Artists, "artists"),
      (Filter::Albums, "albums"),
      (Filter::Playlists, "playlists"),
      (Filter::Podcasts, "shows"),
   ];
   Found {
      best:   items(&answer["best_match"]).find_map(item),
      tracks: items(&answer["tracks"]).filter_map(track).collect(),
      lists:  artists.chain(albums).chain(playlists).chain(shows(&answer["shows"])).collect(),
      next:   pages.into_iter().filter_map(|(filter, name)| Some((filter, next(&answer[name])?))).collect(),
   }
}

/// Anything that says what it is.
pub(super) fn item(item: &Value) -> Option<Item> {
   match item["type"].as_str()? {
      "track" | "episode" => track(item).map(Item::Song),
      _ => list(item).map(Item::List),
   }
}

/// The same, but it has to be something with songs in it.
pub(super) fn list(item: &Value) -> Option<List> {
   match item["type"].as_str()? {
      "album" => album(item),
      "artist" => artist(item),
      "playlist" => playlist(item),
      "show" => show(item),
      _ => None,
   }
}

pub(super) fn recommendations(answer: &Value) -> Vec<Track> {
   let tracks = answer["tracks"].as_array().into_iter().flatten();
   tracks.filter_map(track).collect()
}

/// Who each of the songs is by.
pub(super) fn artists_of_tracks(answer: &Value) -> Vec<String> {
   let tracks = answer["tracks"].as_array().into_iter().flatten();
   tracks.map(|track| artists(&track["artists"])).collect()
}

/// Where Spotify is open right now.
pub(super) fn devices(answer: &Value) -> Vec<Device> {
   let device = |device: &Value| {
      Some(Device {
         id:            text(&device["id"]),
         name:          text(&device["name"])?,
         kind:          match device["type"].as_str().unwrap_or_default().to_lowercase().as_str() {
            "computer" => DeviceKind::Computer,
            "smartphone" | "tablet" => DeviceKind::Phone,
            _ => DeviceKind::Other,
         },
         is_active:     device["is_active"] == true,
         is_restricted: device["is_restricted"] == true,
      })
   };
   answer["devices"].as_array().into_iter().flatten().filter_map(device).collect()
}
