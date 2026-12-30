//! The radio of a song: up to 50 songs that fit to it. Spotify doesn't tell apps what is
//! in its own ones, so we put it together from what it recommends for the song.

use super::{
   Kind,
   List,
   Load,
   Shared,
   Track,
   Tracks,
   shared,
   suggester::Suggester,
   web::{
      Problem,
      Web,
   },
   worker::{
      change,
      either,
   },
};

/// As many as in the ones of Spotify, with the song itself.
const SONGS: usize = 50;

impl Shared {
   pub(super) fn open_radio(&mut self, song: Track) {
      let list = List {
         by: song.artist.clone(),
         cover_url: song.cover_url.clone(),
         ..List::new(Kind::Radio, &song.uri, format!("{} Radio", song.title))
      };
      self.open_clicked(list.clone());
      // It starts with the song itself, so that one can be shown right away.
      let songs = Tracks {
         items: vec![song],
         next: Some(1),
         ..Tracks::default()
      };
      if let Some(shelf) = &mut self.shelf {
         shelf.opened = Some((list, Load::Ready(songs)));
      }
   }
}

/// Loads all the other songs.
pub(super) fn load(generation: u64, web: &mut Web, own: &mut Web, suggester: &mut Suggester, radio: &List) {
   let Some(first) = first_song(radio) else {
      return;
   };
   let loaded = songs(web, own, suggester, first);
   if let Err(problem) = &loaded {
      log::info!("spotify player: no radio: {problem:?}");
   }
   change(generation, |shelf| {
      let Some((list, tracks)) = shelf.opened.as_mut().filter(|(opened, _)| opened == radio) else {
         return;
      };
      match loaded {
         Ok(songs) => {
            list.cover_url.clone_from(&songs[0].cover_url);
            list.count = Some(songs.len() as u64);
            *tracks = Load::Ready(Tracks {
               total: list.count,
               items: songs,
               ..Tracks::default()
            });
         },
         Err(problem) => *tracks = Load::Failed(problem.text().to_owned()),
      }
   });
}

/// `None` if there is nothing to load anymore.
fn first_song(radio: &List) -> Option<Track> {
   let shared = shared();
   let (_, tracks) = shared.shelf.as_ref()?.opened.as_ref().filter(|(opened, _)| opened == radio)?;
   match tracks {
      Load::Ready(tracks) if tracks.next.is_none() => None,
      Load::Ready(tracks) => tracks.items.first().cloned(),
      // Somebody tries it again.
      _ => {
         Some(Track {
            uri: radio.id.clone(),
            ..Track::default()
         })
      },
   }
}

/// The first one is `first` again, there is always another one.
fn songs(web: &mut Web, own: &mut Web, suggester: &mut Suggester, mut first: Track) -> Result<Vec<Track>, Problem> {
   if first.cover_url.is_none() {
      // We don't know the link of the cover for the song that plays.
      match either(web, own, |web| web.track(&first)) {
         Ok(song) => first = song,
         Err(problem) if first.title.is_empty() => return Err(problem),
         Err(_) => {},
      }
   }
   let others = without_doubles(&first, suggester.similar(web, &first, 2 * SONGS as u64)?);
   if others.is_empty() {
      return Err(Problem::NotFound);
   }
   Ok(std::iter::once(first).chain(others).collect())
}

/// The same song can have several links, so this goes by the names.
fn without_doubles(first: &Track, songs: Vec<Track>) -> Vec<Track> {
   let mut all: Vec<Track> = Vec::new();
   for song in songs {
      let is_same = |other: &Track| other.title == song.title && other.artist == song.artist;
      if !is_same(first) && !all.iter().any(is_same) {
         all.push(song);
      }
   }
   all.truncate(SONGS - 1);
   all
}
