//! Requests for albums, artists and podcasts, and for what you listen to.

use serde_json::Value;

use super::{
   Kind,
   List,
   Track,
   Tracks,
   answers,
   web::{
      Problem,
      Web,
   },
};

/// More than that is probably never needed, 50 per request.
const MAX_PAGES: usize = 6;
/// The most that Spotify gives us for these at once.
const FEW: u64 = 10;
/// How many songs of an artist to show at most.
const MAX_SONGS: u64 = 50;

impl Web {
   /// The albums with a heart.
   pub(super) fn saved_albums(&mut self) -> Result<Vec<List>, Problem> {
      self.all_pages("/me/albums", answers::albums)
   }

   /// The podcasts that you follow.
   pub(super) fn saved_shows(&mut self) -> Result<Vec<List>, Problem> {
      self.all_pages("/me/shows", answers::shows)
   }

   fn all_pages(&mut self, path: &str, read: fn(&Value) -> Vec<List>) -> Result<Vec<List>, Problem> {
      let mut lists = Vec::new();
      let mut offset = Some(0);
      for _ in 0..MAX_PAGES {
         let Some(start) = offset else {
            break;
         };
         let page = self.page(path, start)?;
         lists.extend(read(&page));
         offset = answers::next(&page);
      }
      Ok(lists)
   }

   pub(super) fn followed_artists(&mut self) -> Result<Vec<List>, Problem> {
      let mut artists = Vec::new();
      let mut after = String::new();
      for _ in 0..MAX_PAGES {
         let mut query = vec![("type", "artist"), ("limit", "50")];
         if !after.is_empty() {
            query.push(("after", &after));
         }
         let answer = self.get("/me/following", &query)?;
         artists.extend(answers::followed(&answer));
         match answer["artists"]["cursors"]["after"].as_str() {
            Some(next) => next.clone_into(&mut after),
            None => break,
         }
      }
      Ok(artists)
   }

   /// Spotify has no list of these anymore, so this searches for them.
   pub(super) fn songs_of(&mut self, artist: &List, offset: u64) -> Result<Tracks, Problem> {
      let songs = self.songs_by(&artist.name, offset)?;
      let next = Some(offset + FEW).filter(|&next| songs.len() as u64 == FEW && next < MAX_SONGS);
      let is_by = |song: &Track| song.artist.split(", ").any(|name| name == artist.name);
      let albums = if offset == 0 { self.albums_by(artist) } else { Vec::new() };
      Ok(Tracks {
         items: songs.into_iter().filter(is_by).collect(),
         next,
         total: None,
         albums,
      })
   }

   /// The songs are more important, so it's fine if this doesn't work.
   fn albums_by(&mut self, artist: &List) -> Vec<List> {
      let answer = self.get(&format!("/artists/{}/albums", artist.id), &[
         ("include_groups", "album,single"),
         ("limit", &FEW.to_string()),
      ]);
      answer
         .inspect_err(|problem| log::info!("spotify player: no albums of an artist: {problem:?}"))
         .map_or_else(|_| Vec::new(), |answer| answers::albums(&answer))
   }

   /// The album of the song, or who it's by.
   pub(super) fn origin(&mut self, song: &Track, kind: Kind) -> Result<List, Problem> {
      let id = song.uri.strip_prefix("spotify:track:").ok_or(Problem::NotFound)?;
      let song = self.get(&format!("/tracks/{id}"), &[])?;
      let found = if kind == Kind::Album {
         answers::album(&song["album"])
      } else {
         self.artist(&song["artists"][0])
      };
      found.ok_or(Problem::NotFound)
   }

   /// `short` has no picture yet.
   fn artist(&mut self, short: &Value) -> Option<List> {
      let id = short["id"].as_str()?;
      let full = self.get(&format!("/artists/{id}"), &[]).ok();
      full.as_ref().and_then(answers::artist).or_else(|| answers::artist(short))
   }

   /// The last songs, and the links of the lists that they were played from.
   pub(super) fn history(&mut self) -> Result<(Vec<Track>, Vec<String>), Problem> {
      let answer = self.get("/me/player/recently-played", &[("limit", "50")])?;
      let mut songs: Vec<Track> = Vec::new();
      for song in answers::recent(&answer) {
         if !songs.contains(&song) {
            songs.push(song);
         }
      }
      Ok((songs, answers::contexts(&answer)))
   }

   /// Of the last four weeks.
   pub(super) fn top_songs(&mut self) -> Result<Vec<Track>, Problem> {
      Ok(answers::top_songs(&self.top("/me/top/tracks")?))
   }

   pub(super) fn top_artists(&mut self) -> Result<Vec<List>, Problem> {
      Ok(answers::artists_of(&self.top("/me/top/artists")?))
   }

   fn top(&mut self, path: &str) -> Result<Value, Problem> {
      self.get(path, &[("time_range", "short_term"), ("limit", "20")])
   }

   /// Albums and singles with the day they came out.
   pub(super) fn releases(&mut self, artist: &List) -> Result<Vec<(String, List)>, Problem> {
      let answer = self.get(&format!("/artists/{}/albums", artist.id), &[
         ("include_groups", "album,single"),
         ("limit", &FEW.to_string()),
      ])?;
      Ok(answers::releases(&answer))
   }
}
