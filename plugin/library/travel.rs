//! Back and forward, like in a browser. Every page that somebody leaves is remembered
//! together with its songs, so it's there again without loading anything.

use std::sync::Arc;

use super::{
   super::scroll,
   Found,
   Job,
   List,
   Load,
   Page,
   Shelf,
   Tracks,
   home,
   order::Order,
   page::Filter,
   shared,
};

/// Nobody goes back further than this.
const MAX: usize = 30;

/// Everything that decides what is in the middle.
#[derive(Clone, Debug)]
pub(in super::super) struct Spot {
   on_top:          Option<Page>,
   opened:          Option<(List, Load<Tracks>)>,
   order:           Order,
   query:           String,
   found:           Load<Found>,
   found_shown:     Filter,
   expanded:        Option<home::Part>,
   shows_all_songs: bool,
   /// How far it was scrolled.
   offset:          f32,
}

impl Shelf {
   fn spot(&self) -> Spot {
      Spot {
         on_top:          self.on_top,
         opened:          self.opened.clone(),
         order:           self.order.clone(),
         query:           self.query.clone(),
         found:           self.found.clone(),
         found_shown:     self.found_shown,
         expanded:        self.expanded,
         shows_all_songs: self.shows_all_songs,
         offset:          scroll::offset(scroll::SONGS),
      }
   }

   /// Whether it looks the same right now.
   fn is_at(&self, spot: &Spot) -> bool {
      let id = |opened: &Option<(List, Load<Tracks>)>| opened.as_ref().map(|(list, _)| (list.kind, list.id.clone()));
      let is_searching = !spot.query.trim().is_empty();
      match (self.is_searching(), is_searching) {
         (true, true) => self.query == spot.query,
         (false, false) => {
            self.on_top == spot.on_top && (self.on_top.is_some() || id(&self.opened) == id(&spot.opened))
         },
         _ => false,
      }
   }

   /// Has to be called before something else is shown in the middle.
   pub(super) fn remember_spot(&mut self) {
      self.future.clear();
      if self.past.last().is_some_and(|last| self.is_at(last)) {
         self.past.pop();
      }
      self.past.push(Arc::new(self.spot()));
      if self.past.len() > MAX {
         self.past.remove(0);
      }
   }

   /// Whether there is something to go to.
   pub(in super::super) fn can_travel(&self, is_forward: bool) -> bool {
      let spots = if is_forward { &self.future } else { &self.past };
      spots.iter().any(|spot| !self.is_at(spot))
   }

   /// Other songs are in this list now, so it has to be loaded again.
   pub(super) fn forget_songs_of(&mut self, list: &List) {
      for spot in self.past.iter_mut().chain(&mut self.future) {
         if spot.opened.as_ref().is_some_and(|(opened, _)| opened == list) {
            if let Some((_, tracks)) = &mut Arc::make_mut(spot).opened {
               *tracks = Load::Loading;
            }
         }
      }
   }

   /// The list is gone.
   pub(super) fn forget_spots_of(&mut self, list: &List) {
      let is_other = |spot: &Arc<Spot>| spot.opened.as_ref().is_none_or(|(opened, _)| opened != list);
      self.past.retain(is_other);
      self.future.retain(is_other);
   }
}

/// For when something else is shown in the middle soon.
pub(in super::super) fn remember_spot() {
   if let Some(shelf) = &mut shared().shelf {
      shelf.remember_spot();
   }
}

/// Goes one page back or forward. Returns `false` if there is none.
pub(in super::super) fn travel(is_forward: bool) -> bool {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return false;
   };
   let here = Arc::new(shelf.spot());
   let spot = loop {
      let spots = if is_forward { &mut shelf.future } else { &mut shelf.past };
      let Some(spot) = spots.pop() else {
         return false;
      };
      if !shelf.is_at(&spot) {
         break Arc::unwrap_or_clone(spot);
      }
   };
   if is_forward {
      shelf.past.push(here);
   } else {
      shelf.future.push(here);
   }
   shelf.leave();
   shelf.new_name = None;
   shelf.on_top = spot.on_top;
   shelf.query = spot.query;
   shelf.found = spot.found;
   shelf.found_shown = spot.found_shown;
   shelf.expanded = spot.expanded;
   shelf.shows_all_songs = spot.shows_all_songs;
   let is_loaded = spot.opened.as_ref().is_none_or(|(_, tracks)| tracks.ready().is_some());
   shelf.opened = spot.opened;
   shelf.order = spot.order;
   shelf.order.is_chosen = false;
   scroll::come_back(scroll::SONGS, spot.offset);
   let search = (shelf.is_searching() && shelf.found.ready().is_none()).then(|| shelf.query.clone());
   let opened = shelf.opened.as_ref().map(|(list, _)| list).filter(|_| !is_loaded).cloned();
   shared.jobs.retain(|job| !matches!(job, Job::Search(_) | Job::SearchMore { .. } | Job::LoadTracks { .. }));
   if let Some(list) = opened {
      shared.load_songs(list);
   }
   if let Some(query) = search {
      shared.add(Job::Search(query));
   }
   super::wake_up();
   true
}

#[cfg(test)]
mod tests {
   use super::{
      super::{
         super::tests::lock,
         Kind,
         current,
         go_home,
         search,
         show_for_tests,
         show_profile,
         stop,
         tests::a_list,
      },
      *,
   };

   fn open(name: &str) {
      let mut shared = shared();
      shared.open_clicked(a_list(Kind::Album, name));
      let shelf = shared.shelf.as_mut().unwrap();
      shelf.opened.as_mut().unwrap().1 = Load::Ready(Tracks::for_tests(&[name]));
   }

   /// What is in the middle.
   fn here() -> String {
      let shelf = current().unwrap();
      match shelf.page() {
         Page::Found => shelf.query.clone(),
         Page::Opened => shelf.tracks().first().map_or("loading", |track| &track.title).to_owned(),
         page => format!("{page:?}"),
      }
   }

   #[test]
   fn goes_back_and_forward_like_a_browser() {
      let _lock = lock();
      show_for_tests(Shelf::empty());
      assert!(!travel(false) && !current().unwrap().can_travel(false));
      open("one");
      search("words");
      open("two");
      remember_spot();
      show_profile();
      let back: Vec<_> = (0..4).map(|_| (travel(false), here()).1).collect();
      assert_eq!(back, ["two", "words", "one", "Home"]);
      assert!(!travel(false));
      assert!(travel(true) && here() == "one" && current().unwrap().can_travel(true));
      // Something new, so there is nothing to go forward to anymore.
      remember_spot();
      go_home();
      assert!(!travel(true) && travel(false) && here() == "one");
      stop();
   }

   #[test]
   fn loads_changed_lists_again() {
      let _lock = lock();
      show_for_tests(Shelf::empty());
      open("one");
      open("two");
      shared().shelf.as_mut().unwrap().forget_songs_of(&a_list(Kind::Album, "one"));
      assert!(travel(false) && here() == "loading");
      let is_loading = |job: &Job| matches!(job, Job::LoadTracks { list, offset: 0 } if list.id == "one");
      assert!(shared().jobs.iter().any(is_loading));
      shared().shelf.as_mut().unwrap().forget_spots_of(&a_list(Kind::Album, "two"));
      assert!(!travel(true));
      stop();
   }
}
