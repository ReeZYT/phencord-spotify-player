//! The home page. Spotify doesn't give its own one to other apps, so this makes
//! one out of what it does tell: what you listen to, and what is new or similar.
//!
//! Every part is loaded by itself, so that clicks never have to wait long.

use std::{
   collections::BTreeMap,
   sync::Arc,
   time::{
      Duration,
      Instant,
   },
};

use super::{
   Item,
   Kind,
   List,
   Track,
   shared,
   suggester::{
      SIMILAR,
      Suggester,
      random,
   },
   super::source::now_ms,
   web::Web,
   worker::{
      change,
      either,
   },
};

/// Load everything again after this.
const OLD: Duration = Duration::from_mins(10);
const MAX_TILES: usize = 8;
const MAX_ITEMS: usize = 20;
/// How many songs to find similar ones for.
const SEEDS: usize = 3;
/// One request for each of them.
const ARTISTS: usize = 8;
const MS_PER_YEAR: u64 = 31_556_952_000;

/// The parts in the order they are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in super::super) enum Part {
   /// Your lists, first the ones that you played recently.
   Tiles,
   MadeForYou,
   Suggestions,
   Recent,
   TopArtists,
   TopSongs,
   News,
}

impl Part {
   pub(in super::super) const ALL: [Self; 7] = [
      Self::Tiles,
      Self::MadeForYou,
      Self::Suggestions,
      Self::Recent,
      Self::TopArtists,
      Self::TopSongs,
      Self::News,
   ];
   /// Some of them need others that have to be there first.
   const LOADED: [Self; 7] = [
      Self::Recent,
      Self::Tiles,
      Self::MadeForYou,
      Self::TopArtists,
      Self::TopSongs,
      Self::Suggestions,
      Self::News,
   ];
}

#[derive(Clone, Debug, Default)]
pub(in super::super) struct Home {
   items:     BTreeMap<Part, Arc<Vec<Item>>>,
   /// Still has to be loaded. The old items stay there until then.
   missing:   Vec<Part>,
   loaded_at: Option<Instant>,
   /// Links of the lists that you played, the newest one first.
   contexts:  Vec<String>,
}

impl Home {
   pub(in super::super) fn items(&self, part: Part) -> &[Item] {
      self.items.get(&part).map_or(&[], |items| items)
   }

   /// Everything that is there, with the position of the part in [`Part::ALL`].
   pub(in super::super) fn parts(&self) -> impl Iterator<Item = (usize, Part, &[Item])> {
      let parts = Part::ALL.into_iter().enumerate();
      parts.map(|(index, part)| (index, part, self.items(part))).filter(|(.., items)| !items.is_empty())
   }

   pub(in super::super) const fn is_loading(&self) -> bool {
      !self.missing.is_empty()
   }

   pub(super) fn next(&self) -> Option<Part> {
      self.missing.first().copied()
   }

   pub(super) fn load_again(&mut self) {
      self.missing = Part::LOADED.to_vec();
      self.loaded_at = Some(Instant::now());
   }

   pub(super) fn load_if_old(&mut self) {
      if self.loaded_at.is_none_or(|time| time.elapsed() > OLD) {
         self.load_again();
      }
   }

   /// How many lists were played after this one.
   pub(super) fn played(&self, list: &List) -> usize {
      let is_it = |link: &String| if list.kind == Kind::Liked { link.ends_with(":collection") } else { list.uri().as_ref() == Some(link) };
      self.contexts.iter().position(is_it).unwrap_or(usize::MAX)
   }

   fn songs(&self, part: Part) -> impl Iterator<Item = &Track> {
      self.items(part).iter().filter_map(|item| {
         match item {
            Item::Song(track) => Some(track),
            _ => None,
         }
      })
   }

   fn lists(&self, part: Part) -> impl Iterator<Item = &List> {
      self.items(part).iter().filter_map(|item| {
         match item {
            Item::List(list) => Some(list),
            _ => None,
         }
      })
   }

   #[cfg(test)]
   pub(in super::super) fn for_tests(parts: impl IntoIterator<Item = (Part, Vec<Item>)>) -> Self {
      Self {
         items: parts.into_iter().map(|(part, items)| (part, Arc::new(items))).collect(),
         loaded_at: Some(Instant::now()),
         ..Self::default()
      }
   }
}

pub(super) fn load(generation: u64, web: &mut Web, own: &mut Web, suggester: &mut Suggester, part: Part) {
   let (home, lists) = {
      let shared = shared();
      let Some(shelf) = &shared.shelf else {
         return;
      };
      (shelf.home.clone(), shelf.lists.ready().cloned().unwrap_or_default())
   };
   let mut contexts = None;
   let loaded = match part {
      Part::Recent => {
         either(own, web, Web::history).map(|(songs, played_from)| {
            contexts = Some(played_from);
            all_songs(songs)
         })
      },
      Part::Tiles => Ok(tiles(&lists, &home.contexts)),
      Part::MadeForYou => {
         let made_by_spotify = lists.into_iter().filter(|list| list.owner == "spotify");
         Ok(made_by_spotify.map(Item::List).collect())
      },
      Part::TopArtists => either(own, web, Web::top_artists).map(|all| all.into_iter().map(Item::List).collect()),
      Part::TopSongs => either(own, web, Web::top_songs).map(all_songs),
      Part::Suggestions => Ok(all_songs(similar(web, suggester, &home))),
      Part::News => {
         let mut artists: Vec<_> = home.lists(Part::TopArtists).cloned().collect();
         if artists.is_empty() {
            artists = either(own, web, Web::followed_artists).unwrap_or_default();
         }
         artists.truncate(ARTISTS);
         match news(web, own, &artists) {
            Some(albums) => Ok(albums.into_iter().map(Item::List).collect()),
            // A click is more important, so try it again later.
            None => return,
         }
      },
   };
   if let Err(problem) = &loaded {
      log::info!("spotify player: nothing for {part:?} on the home page: {problem:?}");
   }
   change(generation, |shelf| {
      let home = &mut shelf.home;
      home.missing.retain(|missing| *missing != part);
      home.contexts = contexts.unwrap_or_else(|| std::mem::take(&mut home.contexts));
      if let Ok(items) = loaded {
         home.items.insert(part, Arc::new(items));
      }
   });
}

fn all_songs(songs: Vec<Track>) -> Vec<Item> {
   songs.into_iter().take(MAX_ITEMS).map(Item::Song).collect()
}

/// The liked songs first, then what was played, then all the others.
fn tiles(lists: &[List], contexts: &[String]) -> Vec<Item> {
   let liked = lists.iter().filter(|list| list.kind == Kind::Liked);
   let played = contexts.iter().filter_map(|link| lists.iter().find(|list| list.uri().as_ref() == Some(link)));
   let mut tiles: Vec<&List> = Vec::new();
   for list in liked.chain(played).chain(lists) {
      if tiles.len() < MAX_TILES && !tiles.contains(&list) {
         tiles.push(list);
      }
   }
   tiles.into_iter().cloned().map(Item::List).collect()
}

/// Songs that you probably don't know, but that are close to what you listen to.
fn similar(web: &mut Web, suggester: &mut Suggester, home: &Home) -> Vec<Track> {
   let known: Vec<_> = home.songs(Part::TopSongs).chain(home.songs(Part::Recent)).cloned().collect();
   let mut seeds = known.clone();
   let mut found: Vec<Vec<Track>> = Vec::new();
   for _ in 0..SEEDS.min(known.len()) {
      let seed = seeds.swap_remove(random(seeds.len()));
      match suggester.similar(web, &seed, SIMILAR) {
         Ok(songs) => found.push(songs),
         Err(problem) => {
            log::info!("spotify player: no similar songs: {problem:?}");
            break;
         },
      }
   }
   // One of each after the other, so that it's not only about one of the seeds.
   let longest = found.iter().map(Vec::len).max().unwrap_or(0);
   let mut songs: Vec<Track> = Vec::new();
   for index in 0..longest {
      for song in found.iter().filter_map(|songs| songs.get(index)) {
         let is_same = |other: &Track| other.title == song.title && other.artist == song.artist;
         if !known.iter().chain(&songs).any(is_same) {
            songs.push(song.clone());
         }
      }
   }
   songs
}

/// The newest albums of these artists. `None` if something was clicked meanwhile.
fn news(web: &mut Web, own: &mut Web, artists: &[List]) -> Option<Vec<List>> {
   let mut albums: Vec<(String, List)> = Vec::new();
   for artist in artists {
      if !shared().jobs.is_empty() {
         return None;
      }
      match either(own, web, |web| web.releases(artist)) {
         Ok(releases) => albums.extend(releases),
         Err(problem) => {
            log::info!("spotify player: no new albums: {problem:?}");
            break;
         },
      }
   }
   // Dates look like 2026-12-29, or only 2026.
   let last_year = (1970 + now_ms() / MS_PER_YEAR - 1).to_string();
   albums.retain(|(date, _)| *date >= last_year);
   albums.sort_by(|(a, _), (b, _)| b.cmp(a));
   let mut new: Vec<List> = Vec::new();
   for (_, album) in albums {
      if new.len() < MAX_ITEMS && !new.iter().any(|other| other.name == album.name && other.by == album.by) {
         new.push(album);
      }
   }
   Some(new)
}

#[cfg(test)]
#[path = "home_tests.rs"]
mod tests;
