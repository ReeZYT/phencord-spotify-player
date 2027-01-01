//! Requests for albums, artists and podcasts, and for what you listen to.

use serde_json::Value;

use super::{
   Kind,
   List,
   Release,
   Section,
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
      let sections = if offset == 0 { self.sections_of(artist) } else { Vec::new() };
      Ok(Tracks {
         items: songs.into_iter().filter(is_by).collect(),
         next,
         total: None,
         sections,
      })
   }

   /// The songs are more important, so it's fine if this doesn't work.
   fn sections_of(&mut self, artist: &List) -> Vec<Section> {
      let mut sections = Vec::new();
      for release in Release::ALL {
         match self.releases_by(artist, release, 0) {
            Ok((items, next)) if !items.is_empty() => {
               sections.push(Section {
                  release,
                  items,
                  next,
                  is_open: false,
               });
            },
            Ok(_) => {},
            Err(problem) => log::info!("spotify player: no {release:?} of an artist: {problem:?}"),
         }
      }
      sections
   }

   /// Albums of this kind, and where the next ones start. Spotify has some of them twice.
   pub(super) fn releases_by(
      &mut self,
      artist: &List,
      release: Release,
      offset: u64,
   ) -> Result<(Vec<List>, Option<u64>), Problem> {
      let group = match release {
         Release::Album => "album",
         Release::Single => "single",
         Release::Guest => "appears_on",
      };
      let answer = self.get(&format!("/artists/{}/albums", artist.id), &[
         ("include_groups", group),
         ("limit", &FEW.to_string()),
         ("offset", &offset.to_string()),
      ])?;
      let mut albums: Vec<List> = Vec::new();
      for album in answers::albums(&answer) {
         if !albums.contains(&album) {
            albums.push(album);
         }
      }
      Ok((albums, answers::next(&answer)))
   }

   /// The playlist, album, artist or podcast with this link.
   pub(super) fn list(&mut self, link: &str) -> Result<List, Problem> {
      let mut parts = link.strip_prefix("spotify:").ok_or(Problem::NotFound)?.splitn(2, ':');
      let (kind, id) = parts.next().zip(parts.next()).ok_or(Problem::NotFound)?;
      let path = match kind {
         "playlist" => "playlists",
         "album" => "albums",
         "artist" => "artists",
         "show" => "shows",
         _ => return Err(Problem::NotFound),
      };
      // Without the songs in it.
      let fields = [("fields", "type,id,name,description,public,images,snapshot_id,owner(id,display_name)")];
      let query = if kind == "playlist" { &fields[..] } else { &[] };
      let mut answer = self.get(&format!("/{path}/{id}"), query)?;
      answer["type"] = kind.into();
      answers::list(&answer).ok_or(Problem::NotFound)
   }

   /// The album of the song, or who it's by. That's the one of its artists with this name, or
   /// the first one.
   pub(super) fn origin(&mut self, song: &Track, kind: Kind, name: &str) -> Result<List, Problem> {
      let id = song.uri.strip_prefix("spotify:track:").ok_or(Problem::NotFound)?;
      let song = self.get(&format!("/tracks/{id}"), &[])?;
      let found = if kind == Kind::Album {
         answers::album(&song["album"])
      } else {
         // Commas are between the names and sometimes in them, so this can be a part of one.
         let artists = song["artists"].as_array().map_or(&[][..], Vec::as_slice);
         let is_called = |artist: &&Value| artist["name"] == name;
         let has = |artist: &&Value| !name.is_empty() && artist["name"].as_str().is_some_and(|all| all.contains(name));
         let chosen = artists.iter().find(is_called).or_else(|| artists.iter().find(has)).or(artists.first());
         self.artist(chosen.ok_or(Problem::NotFound)?)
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
