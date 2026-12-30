//! Knows which songs are in your lists and changes them. Runs on the thread of
//! `worker`, the clicks for it are in `picker`.

use std::{
   collections::HashMap,
   sync::Arc,
};

use super::{
   super::language::say_with,
   Kind,
   List,
   Load,
   Shelf,
   Track,
   shared,
   shelf::{
      Contents,
      Notice,
   },
   web::{
      Problem,
      Web,
   },
   worker::change,
};

/// Reads all songs of your lists, one page at a time so that clicks don't have to
/// wait for it.
#[derive(Default)]
pub(super) struct Reader {
   current:                Option<(List, u64)>,
   songs:                  HashMap<String, String>,
   /// Spotify didn't want to anymore.
   pub(super) has_stopped: bool,
}

impl Reader {
   pub(super) fn read_page(&mut self, generation: u64, own: &mut Web, list: List) {
      let is_same = |(current, _): &(List, u64)| *current == list && current.version == list.version;
      let offset = self.current.take_if(|current| is_same(current)).map(|(_, offset)| offset);
      if offset.is_none() {
         self.songs.clear();
      }
      let page = match own.links(&list, offset.unwrap_or(0)) {
         Ok(page) => page,
         Err(problem) => {
            log::info!("spotify player: could not read which songs are in a playlist: {problem:?}");
            self.has_stopped = true;
            return;
         },
      };
      for track in page.items {
         self.songs.insert(track.saved_as.clone(), track.saved_as.clone());
         self.songs.insert(track.uri, track.saved_as);
      }
      if let Some(next) = page.next {
         self.current = Some((list, next));
         return;
      }
      let contents = Contents {
         version: list.version,
         songs:   Arc::new(std::mem::take(&mut self.songs)),
      };
      change(generation, |shelf| {
         shelf.contents.insert(list.id, contents);
      });
   }
}

/// Adds the song to these lists, or removes it from the ones that have it.
pub(super) fn save(generation: u64, own: &mut Web, track: &Track, lists: &[List]) {
   let mut done = Vec::new();
   for list in lists {
      let saved_as = {
         let shared = shared();
         let contents = shared.shelf.as_ref().and_then(|shelf| shelf.contents.get(&list.id));
         contents.and_then(|contents| contents.songs.get(&track.uri).cloned())
      };
      let result = match &saved_as {
         Some(link) => own.remove(list, link),
         None => own.add(list, &track.uri),
      };
      match result {
         Ok(version) => {
            let text = if saved_as.is_some() { "Removed from {}" } else { "Added to {}" };
            done.push(say_with(text, list.title()));
            change(generation, |shelf| {
               shelf.song_changed(list, track, saved_as.as_deref(), version);
            });
         },
         Err(problem) => {
            let text = explain(&problem);
            change(generation, |shelf| shelf.notice = Some(Notice::new(text)));
            return;
         },
      }
   }
   let text = match done.as_slice() {
      [only] => only.clone(),
      _ => "Changes saved".to_owned(),
   };
   change(generation, |shelf| shelf.notice = Some(Notice::new(text)));
}

/// Removes a song of an opened list from it.
pub(super) fn remove(generation: u64, own: &mut Web, track: &Track, list: &List) {
   let result = own.remove(list, &track.saved_as);
   change(generation, |shelf| {
      let text = match result {
         Ok(version) => {
            shelf.song_changed(list, track, Some(&track.saved_as), version);
            say_with("Removed from {}", list.title())
         },
         Err(problem) => explain(&problem),
      };
      shelf.notice = Some(Notice::new(text));
   });
}

/// Makes a playlist with this song.
pub(super) fn create(generation: u64, own: &mut Web, name: &str, track: &Track) {
   match own.create(name) {
      Ok(list) => {
         let new = list.clone();
         change(generation, |shelf| {
            shelf.contents.insert(new.id.clone(), Contents {
               version: new.version.clone(),
               ..Contents::default()
            });
            if let Load::Ready(lists) = &mut shelf.lists {
               let position = lists.iter().take_while(|list| list.kind == Kind::Liked).count();
               lists.insert(position, new);
            }
         });
         save(generation, own, track, &[list]);
      },
      Err(problem) => {
         let text = explain(&problem);
         change(generation, |shelf| shelf.notice = Some(Notice::new(text)));
      },
   }
}

impl Shelf {
   /// Shows the change without asking Spotify for everything again. `removed` is
   /// the link that isn't in the list anymore, without one the song is new.
   pub(super) fn song_changed(
      &mut self,
      list: &List,
      track: &Track,
      removed: Option<&str>,
      version: Option<String>,
   ) {
      if let Some(contents) = self.contents.get_mut(&list.id) {
         let songs = Arc::make_mut(&mut contents.songs);
         if let Some(link) = removed {
            songs.retain(|_, saved_as| saved_as != link);
         } else {
            songs.insert(track.uri.clone(), track.uri.clone());
         }
         if let Some(version) = &version {
            contents.version.clone_from(version);
         }
      }
      let mut difference = if removed.is_some() { -1 } else { 1 };
      if let Some((opened, Load::Ready(tracks))) = &mut self.opened {
         if opened == list {
            let before = tracks.items.len();
            if let Some(link) = removed {
               tracks.items.retain(|other| other.saved_as != link);
               difference = tracks.items.len() as i64 - before as i64;
               tracks.next = tracks.next.map(|next| next.saturating_add_signed(difference));
            } else if list.kind == Kind::Liked {
               // The new ones are at the top there.
               tracks.items.insert(0, track.clone());
               tracks.next = tracks.next.map(|next| next + 1);
            } else if tracks.next.is_none() {
               tracks.items.push(track.clone());
            }
         }
      }
      let lists = match &mut self.lists {
         Load::Ready(lists) => lists.iter_mut(),
         _ => Default::default(),
      };
      let opened = self.opened.iter_mut().map(|(opened, _)| opened);
      for other in lists.chain(opened).filter(|other| *other == list) {
         other.count = other.count.map(|count| count.saturating_add_signed(difference));
         if let Some(version) = &version {
            other.version.clone_from(version);
         }
      }
   }
}

fn explain(problem: &Problem) -> String {
   log::info!("spotify player: could not change the playlist: {problem:?}");
   match problem {
      Problem::NotAllowed => "Spotify doesn't let you change this".to_owned(),
      Problem::NoAccess => "Sign in to Spotify again to change playlists".to_owned(),
      problem => problem.text().to_owned(),
   }
}
