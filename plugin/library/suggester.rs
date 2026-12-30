//! Finds songs that fit to a playlist but aren't in it.

use super::{
   Kind,
   List,
   Track,
   web::{
      Problem,
      Web,
   },
};

/// 50 songs per page.
const MAX_PAGES: usize = 10;
/// How many songs of the playlist to start from before giving up.
const TRIES: usize = 4;
/// How many songs to ask for to find a new one.
pub(super) const SIMILAR: u64 = 20;

#[derive(Default)]
pub(super) struct Suggester {
   /// The playlist that `songs` are from.
   playlist:           Option<List>,
   songs:              Vec<Track>,
   /// Already suggested.
   used:               Vec<Track>,
   /// Spotify only answers this for some older apps.
   no_recommendations: bool,
}

impl Suggester {
   /// `link` is the one of the playlist.
   pub(super) fn next(&mut self, web: &mut Web, link: &str) -> Result<Track, Problem> {
      self.open(web, link)?;
      for _ in 0..TRIES {
         let Some(start) = pick(&self.songs).cloned() else {
            break;
         };
         let songs = self.similar(web, &start, SIMILAR)?;
         let new: Vec<Track> = songs.into_iter().filter(|song| self.is_new(song)).collect();
         if let Some(song) = pick(&new) {
            self.used.push(song.clone());
            return Ok(song.clone());
         }
      }
      Err(Problem::NotFound)
   }

   fn open(&mut self, web: &mut Web, link: &str) -> Result<(), Problem> {
      let id = link.strip_prefix("spotify:playlist:").ok_or(Problem::NotFound)?;
      if self.playlist.as_ref().is_some_and(|list| list.id == id) {
         return Ok(());
      }
      let list = List::new(Kind::Playlist, id, "");
      let mut songs = Vec::new();
      let mut offset = Some(0);
      for _ in 0..MAX_PAGES {
         let Some(start) = offset else {
            break;
         };
         let page = web.tracks(&list, start)?;
         songs.extend(page.items);
         offset = page.next;
      }
      self.songs = songs;
      self.used.clear();
      self.playlist = Some(list);
      Ok(())
   }

   /// Spotify's own suggestions if we get them, otherwise more of the same artist.
   /// There can be fewer than `count`, that's 100 at most.
   pub(super) fn similar(&mut self, web: &mut Web, song: &Track, count: u64) -> Result<Vec<Track>, Problem> {
      if !self.no_recommendations {
         match web.recommendations(song, count) {
            Err(problem @ (Problem::NoAccess | Problem::TooManyRequests(_))) => return Err(problem),
            Err(problem) => {
               log::info!("spotify player: no recommendations, using the artists: {problem:?}");
               self.no_recommendations = true;
            },
            songs => return songs,
         }
      }
      let artist = song.artist.split(", ").next().unwrap_or_default();
      let mut songs = web.songs_by(artist, random(3) as u64 * 10)?;
      songs.retain(|song| song.artist.split(", ").any(|name| name == artist));
      Ok(songs)
   }

   /// The same song can have several links, so this goes by the names.
   fn is_new(&self, song: &Track) -> bool {
      let mut known = self.songs.iter().chain(&self.used);
      !known.any(|known| known.title == song.title && known.artist == song.artist)
   }
}

fn pick<T>(from: &[T]) -> Option<&T> {
   from.get(random(from.len()))
}

/// A random number below `end`.
pub(super) fn random(end: usize) -> usize {
   let mut bytes = [0; 8];
   // Without randomness it's always the first one, that's still a song.
   let _ = getrandom::getrandom(&mut bytes);
   (u64::from_le_bytes(bytes) % end.max(1) as u64) as usize
}
