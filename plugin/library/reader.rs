//! Reads which songs are in your lists, one page at a time so that clicks don't have
//! to wait for it. Runs on the thread of `worker`.
//!
//! Spotify only allows a few requests with a login of our own, and then it can take
//! hours until it answers again. So it also asks with Discord's login, and goes on
//! where it stopped.

use std::{
   collections::{
      HashMap,
      HashSet,
   },
   sync::Arc,
   time::{
      Duration,
      Instant,
   },
};

use super::{
   Kind,
   List,
   Shelf,
   contents::{
      Begun,
      Contents,
   },
   shared,
   web::{
      Problem,
      Web,
   },
   worker::change,
};

/// Wait this long after Spotify didn't answer.
const REST: Duration = Duration::from_mins(1);

/// What we know about one of the two logins.
#[derive(Default)]
struct Way {
   /// Until then Spotify doesn't want to be asked.
   rests_until: Option<Instant>,
   /// Ids of the lists that it can't read.
   refused:     Vec<String>,
}

impl Way {
   /// How long it has to wait before it can read this list. `None` if it never can.
   fn rest(&self, id: &str) -> Option<Duration> {
      let is_refused = self.refused.iter().any(|refused| refused == id);
      let rest = self.rests_until.map_or(Duration::ZERO, |until| until.saturating_duration_since(Instant::now()));
      (!is_refused).then_some(rest)
   }
}

#[derive(Default)]
pub(super) struct Reader {
   /// Our own login and Discord's.
   ways: [Way; 2],
}

impl Reader {
   /// The next list whose songs we don't know, and how long to wait before that. The
   /// one that was begun comes first, then the short ones.
   pub(super) fn next(&self, shelf: &Shelf) -> Option<(Duration, List)> {
      let begun = shelf.known.begun.as_ref().map(|begun| &begun.id);
      let lists = shelf.unread().filter_map(|list| Some((self.rest(&list.id)?, list)));
      let next = lists.min_by_key(|(rest, list)| (*rest, begun != Some(&list.id), list.count));
      next.map(|(rest, list)| (rest, list.clone()))
   }

   fn rest(&self, id: &str) -> Option<Duration> {
      self.ways.iter().filter_map(|way| way.rest(id)).min()
   }

   /// Somebody could have changed who can see a list.
   pub(super) fn try_all_again(&mut self) {
      self.ways.iter_mut().for_each(|way| way.refused.clear());
   }

   pub(super) fn read_page(&mut self, generation: u64, own: &mut Web, web: &mut Web, list: &List) {
      let can_ask = |way: &Way| way.rest(&list.id) == Some(Duration::ZERO);
      let Some(way) = self.ways.iter().position(can_ask) else {
         return;
      };
      let begun = shared().shelf.as_ref().and_then(|shelf| shelf.known.begun.clone());
      let begun = begun.filter(|begun| begun.id == list.id && begun.contents.version == list.version);
      let mut begun = begun.unwrap_or_else(|| Begun::new(list));
      let login = [own, web].into_iter().nth(way);
      let Some(page) = login.map(|login| login.links(list, begun.next)) else {
         return;
      };
      let page = match page {
         Ok(page) => page,
         Err(problem) => {
            self.ways[way].failed(&list.id, &problem);
            // So that it goes on there, even after a restart.
            change(generation, |shelf| shelf.knows_more = true);
            return;
         },
      };
      let songs = Arc::make_mut(&mut begun.contents.songs);
      for track in page.items {
         songs.insert(track.saved_as.clone(), track.saved_as.clone());
         songs.insert(track.uri, track.saved_as);
      }
      let next = page.next.filter(|_| list.kind != Kind::Liked || !knows_all_likes(songs, page.total));
      change(generation, |shelf| {
         if let Some(next) = next {
            shelf.known.begun = Some(Begun { next, ..begun });
         } else {
            shelf.known.begun = None;
            shelf.known.lists.insert(begun.id, begun.contents);
            shelf.knows_more = true;
         }
      });
   }
}

impl Way {
   fn failed(&mut self, id: &str, problem: &Problem) {
      log::info!("spotify player: could not read which songs are in a playlist: {problem:?}");
      match problem {
         Problem::NotAllowed | Problem::NotFound => self.refused.push(id.to_owned()),
         Problem::TooManyRequests(pause) => self.rests_until = Some(Instant::now() + *pause),
         _ => self.rests_until = Some(Instant::now() + REST),
      }
   }
}

/// New liked songs are always at the top. So together with the ones that we knew
/// before these can be all of them already, there are often thousands.
fn knows_all_likes(songs: &mut HashMap<String, String>, total: Option<u64>) -> bool {
   let known = shared().shelf.as_ref().and_then(|shelf| {
      let known: &Contents = shelf.known.lists.get("")?;
      Some(Arc::clone(&known.songs))
   });
   let Some(known) = known.filter(|known| songs.keys().any(|link| known.contains_key(link))) else {
      return false;
   };
   let links: HashSet<_> = known.values().chain(songs.values()).collect();
   let is_all = Some(links.len() as u64) == total;
   if is_all {
      songs.extend(known.iter().map(|(link, saved_as)| (link.clone(), saved_as.clone())));
   }
   is_all
}

#[cfg(test)]
#[path = "reader_tests.rs"]
mod tests;
