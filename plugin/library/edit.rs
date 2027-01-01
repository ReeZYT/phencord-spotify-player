//! Changes which songs are in your lists. Runs on the thread of `worker`, the
//! clicks for it are in `picker`.

use std::sync::Arc;

use super::{
   super::language::say_with,
   Kind,
   List,
   Load,
   Shelf,
   Track,
   contents::Contents,
   shared,
   shelf::Notice,
   web::{
      Problem,
      Web,
   },
   worker::change,
};

/// For [`Track::added`]. It's newer than every date there.
const JUST_NOW: &str = "now";

/// The songs with the links that Spotify saved in this list, without one for the songs that
/// aren't in there as far as we know.
fn saved_as<'a>(tracks: &'a [Track], list: &List) -> Vec<(&'a Track, Option<String>)> {
   let shared = shared();
   let contents = shared.shelf.as_ref().and_then(|shelf| shelf.known.lists.get(&list.id));
   let find = |track: &Track| contents.and_then(|contents| contents.songs.get(&track.uri).cloned());
   tracks.iter().map(|track| (track, find(track))).collect()
}

/// Adds the songs to these lists, or removes them from the ones that have all of them.
pub(super) fn save(generation: u64, own: &mut Web, tracks: &[Track], lists: &[List]) {
   let mut done = Vec::new();
   for list in lists {
      let songs = saved_as(tracks, list);
      let is_there = songs.iter().all(|(_, link)| link.is_some());
      let songs: Vec<_> = songs.into_iter().filter(|(_, link)| link.is_some() == is_there).collect();
      let links: Vec<_> = songs.iter().map(|(track, link)| link.clone().unwrap_or_else(|| track.uri.clone())).collect();
      let result = if is_there { own.remove(list, &links) } else { own.add(list, &links) };
      match result {
         Ok(version) => {
            let text = if is_there { "Removed from {}" } else { "Added to {}" };
            done.push(say_with(text, list.title()));
            change(generation, |shelf| {
               for (track, link) in songs {
                  shelf.song_changed(list, track, link.as_deref(), version.clone());
               }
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

/// Somebody has dragged the songs there. The ones that are in it stay.
pub(super) fn add(generation: u64, own: &mut Web, tracks: &[Track], list: &List) {
   let new = saved_as(tracks, list).into_iter().filter(|(_, link)| link.is_none());
   let new: Vec<_> = new.map(|(track, _)| track.clone()).collect();
   if new.is_empty() {
      let text = say_with("Already in {}", list.title());
      change(generation, |shelf| shelf.notice = Some(Notice::new(text)));
      return;
   }
   save(generation, own, &new, std::slice::from_ref(list));
}

/// Removes songs of an opened list from it.
pub(super) fn remove(generation: u64, own: &mut Web, tracks: &[Track], list: &List) {
   let links: Vec<_> = tracks.iter().map(|track| track.saved_as.clone()).collect();
   let result = own.remove(list, &links);
   change(generation, |shelf| {
      let text = match result {
         Ok(version) => {
            for track in tracks {
               shelf.song_changed(list, track, Some(&track.saved_as), version.clone());
            }
            say_with("Removed from {}", list.title())
         },
         Err(problem) => explain(&problem),
      };
      shelf.notice = Some(Notice::new(text));
   });
}

/// Makes a playlist with these songs, it's opened if there are none.
pub(super) fn create(generation: u64, own: &mut Web, name: &str, tracks: &[Track]) {
   match own.create(name) {
      Ok(list) => {
         let new = list.clone();
         change(generation, |shelf| {
            shelf.known.lists.insert(new.id.clone(), Contents {
               version: new.version.clone(),
               ..Contents::default()
            });
            if let Load::Ready(lists) = &mut shelf.lists {
               let position = lists.iter().take_while(|list| list.kind == Kind::Liked).count();
               lists.insert(position, new);
            }
         });
         if tracks.is_empty() {
            {
               let mut shared = shared();
               if shared.generation == generation {
                  shared.open_clicked(list);
               }
            }
            change(generation, |shelf| shelf.notice = Some(Notice::new("Click on the name to change it")));
            return;
         }
         save(generation, own, tracks, &[list]);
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
      self.marked.clear();
      self.forget_songs_of(list);
      if let Some(contents) = self.known.lists.get_mut(&list.id) {
         self.knows_more = true;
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
            let mut new = Track {
               added: JUST_NOW.to_owned(),
               ..track.clone()
            };
            if let Some(link) = removed {
               let gone = tracks.items.extract_if(.., |other| other.saved_as == link);
               let gone: Vec<_> = gone.map(|track| track.place).collect();
               tracks.close_gaps(&gone);
               difference = -(gone.len() as i64);
               tracks.next = tracks.next.map(|next| next.saturating_add_signed(difference));
            } else if list.kind == Kind::Liked {
               // The new ones are at the top there.
               tracks.items.iter_mut().for_each(|track| track.place += 1);
               new.place = 0;
               tracks.items.insert(0, new);
               tracks.next = tracks.next.map(|next| next + 1);
            } else if tracks.next.is_none() {
               new.place = tracks.end();
               tracks.items.push(new);
            }
            tracks.total = tracks.total.map(|total| total.saturating_add_signed(difference));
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

pub(super) fn explain(problem: &Problem) -> String {
   log::info!("spotify player: could not change the playlist: {problem:?}");
   match problem {
      Problem::NotAllowed => "Spotify doesn't let you change this".to_owned(),
      Problem::NoAccess => "Sign in to Spotify again to change playlists".to_owned(),
      problem => problem.text().to_owned(),
   }
}
