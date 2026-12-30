//! Saves albums in your library, and follows artists and podcasts. For Spotify that's
//! the same.

use super::{
   super::language::say_with,
   Job,
   Kind,
   List,
   Load,
   Shelf,
   shared,
   shelf::Notice,
   web::{
      Problem,
      Web,
   },
   worker::change,
};

impl Kind {
   /// Playlists have other rules, and the liked songs are always there.
   pub(super) const fn can_be_kept(self) -> bool {
      matches!(self, Self::Album | Self::Artist | Self::Show)
   }
}

impl Shelf {
   /// `None` if it isn't possible, or if we don't know it yet.
   pub(in super::super) fn is_kept(&self, list: &List) -> Option<bool> {
      self.me.as_ref()?;
      self.kept.get(&list.uri()?).copied()
   }

   /// Your lists of this kind, `None` if they aren't loaded.
   pub(super) const fn mine(&mut self, kind: Kind) -> Option<&mut Option<Load<Vec<List>>>> {
      match kind {
         Kind::Album => Some(&mut self.albums),
         Kind::Artist => Some(&mut self.artists),
         Kind::Show => Some(&mut self.shows),
         Kind::Liked | Kind::Playlist | Kind::Radio => None,
      }
   }
}

/// For the opened list.
pub(in super::super) fn toggle_kept() {
   let mut shared = shared();
   let Some(shelf) = &shared.shelf else {
      return;
   };
   let opened = shelf.opened.as_ref().map(|(list, _)| list);
   if let Some((list, is_kept)) = opened.and_then(|list| Some((list.clone(), shelf.is_kept(list)?))) {
      shared.add(Job::Keep {
         list,
         is_kept: !is_kept,
      });
   }
}

impl Web {
   fn is_kept(&mut self, link: &str) -> Result<bool, Problem> {
      Ok(self.get("/me/library/contains", &[("uris", link)])?[0] == true)
   }

   fn keep(&mut self, link: &str, is_kept: bool) -> Result<(), Problem> {
      let method = if is_kept { "PUT" } else { "DELETE" };
      self.request(method, "/me/library", &[("uris", link)], None).map(|_| ())
   }
}

/// Finds out whether it's in your library.
pub(super) fn check(generation: u64, own: &mut Web, list: &List) {
   let Some(link) = list.uri() else {
      return;
   };
   match own.is_kept(&link) {
      Ok(is_kept) => {
         change(generation, |shelf| {
            shelf.kept.insert(link, is_kept);
         });
      },
      Err(Problem::NoAccess) => {},
      Err(problem) => log::info!("spotify player: could not check the library: {problem:?}"),
   }
}

pub(super) fn save(generation: u64, own: &mut Web, list: List, is_kept: bool) {
   let Some(link) = list.uri() else {
      return;
   };
   let result = own.keep(&link, is_kept);
   change(generation, |shelf| {
      let text = match result {
         Ok(()) => {
            let text = match (list.kind, is_kept) {
               (Kind::Album, true) => "Saved {}",
               (Kind::Album, false) => "{} isn't saved anymore",
               (_, true) => "You follow {} now",
               (_, false) => "You don't follow {} anymore",
            };
            shelf.kept.insert(link, is_kept);
            let text = say_with(text, list.title());
            if let Some(Some(Load::Ready(mine))) = shelf.mine(list.kind) {
               mine.retain(|other| *other != list);
               if is_kept {
                  mine.insert(0, list);
               }
            }
            text
         },
         Err(problem) => {
            log::info!("spotify player: could not change the library: {problem:?}");
            match problem {
               // Older logins may not follow anyone.
               Problem::NotAllowed | Problem::NoAccess => "Sign in again on the left first".to_owned(),
               problem => problem.text().to_owned(),
            }
         },
      };
      shelf.notice = Some(Notice::new(text));
   });
}

#[cfg(test)]
mod tests {
   use serde_json::json;

   use super::{
      super::{
         super::tests::lock,
         current,
         show_for_tests,
         stop,
         tests::{
            a_list,
            server,
         },
      },
      *,
   };

   #[test]
   fn follows_an_artist_and_stops_that_again() {
      let _lock = lock();
      let artist = a_list(Kind::Artist, "dido");
      show_for_tests(Shelf {
         me: Some("me".to_owned()),
         artists: Some(Load::Ready(vec![a_list(Kind::Artist, "other")])),
         ..Shelf::empty()
      });
      let generation = shared().generation;
      let (mut own, requests) = server(|request| {
         if request.starts_with("GET") { (200, json!([false])) } else { (200, serde_json::Value::Null) }
      });
      let names = || {
         let artists = current().unwrap().artists.unwrap();
         artists.ready().unwrap().iter().map(|list| list.name.clone()).collect::<Vec<_>>()
      };
      assert_eq!(current().unwrap().is_kept(&artist), None);
      check(generation, &mut own, &artist);
      assert_eq!(current().unwrap().is_kept(&artist), Some(false));
      save(generation, &mut own, artist.clone(), true);
      assert_eq!(current().unwrap().is_kept(&artist), Some(true));
      assert_eq!(names(), ["dido", "other"]);
      save(generation, &mut own, artist, false);
      assert_eq!(names(), ["other"]);
      assert_eq!(current().unwrap().notice.unwrap().text, "You don't follow dido anymore");
      assert_eq!(requests.try_iter().collect::<Vec<_>>(), [
         "GET /me/library/contains?uris=spotify%3Aartist%3Adido",
         "PUT /me/library?uris=spotify%3Aartist%3Adido",
         "DELETE /me/library?uris=spotify%3Aartist%3Adido",
      ]);
      stop();
   }

   #[test]
   fn an_old_login_may_not_do_that() {
      let _lock = lock();
      show_for_tests(Shelf::empty());
      let generation = shared().generation;
      let (mut own, _requests) = server(|_| (403, serde_json::Value::Null));
      save(generation, &mut own, a_list(Kind::Artist, "dido"), true);
      assert_eq!(current().unwrap().notice.unwrap().text, "Sign in again on the left first");
      stop();
   }
}
