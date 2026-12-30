//! Reading the songs of your lists from the tiny web server.

use super::{
   super::{
      super::tests::lock,
      Load,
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
use serde_json::{
   Value,
   json,
};

/// Answers with these liked songs, the first page only has one of them.
fn likes(first: &str, others: &[&str]) -> Value {
   let songs = std::iter::once(&first).chain(others).map(|name| {
      json!({ "track": { "type": "track", "uri": format!("spotify:track:{name}"), "name": name, "duration_ms": 1 } })
   });
   let songs: Vec<_> = songs.collect();
   json!({ "items": songs, "total": 3, "next": "more", "offset": 0, "limit": 50 })
}

#[test]
fn reads_only_the_new_liked_songs() {
   let _lock = lock();
   let known = ["a", "b"].map(|name| (format!("spotify:track:{name}"), format!("spotify:track:{name}")));
   let known = Contents {
      version: "old".to_owned(),
      songs:   Arc::new(known.into()),
   };
   let liked = List {
      version: "new".to_owned(),
      ..a_list(Kind::Liked, "")
   };
   let mut shelf = Shelf {
      lists: Load::Ready(vec![liked.clone()]),
      ..Shelf::empty()
   }
   .owned_by_me();
   shelf.known.lists.insert(String::new(), known);
   show_for_tests(shelf);
   let generation = shared().generation;
   let (mut own, requests) = server(|_| (200, likes("c", &["b"])));
   let (mut web, _requests) = server(|_| (404, Value::Null));
   let mut reader = Reader::default();
   assert!(reader.next(&current().unwrap()).is_some());
   reader.read_page(generation, &mut own, &mut web, &liked);
   let shelf = current().unwrap();
   assert!(reader.next(&shelf).is_none(), "one page is enough");
   assert!(["a", "b", "c"].iter().all(|name| shelf.is_saved(&format!("spotify:track:{name}"))));
   assert_eq!(requests.try_iter().count(), 1);
   stop();
}

/// One page with this song, there are always more.
fn page(name: &str, offset: u64) -> Value {
   let song = json!({ "type": "track", "uri": format!("spotify:track:{name}"), "name": name });
   json!({ "items": [{ "item": song }], "next": "more", "offset": offset, "limit": 50 })
}

#[test]
fn goes_on_with_the_other_login() {
   let _lock = lock();
   let (party, secret) = (a_list(Kind::Playlist, "party"), a_list(Kind::Playlist, "secret"));
   let shelf = Shelf {
      lists: Load::Ready(vec![party.clone(), secret.clone()]),
      ..Shelf::empty()
   };
   show_for_tests(shelf.owned_by_me());
   let generation = shared().generation;
   let (mut own, own_requests) = server(|request| {
      if request.contains("offset=0") { (200, page("a", 0)) } else { (429, Value::Null) }
   });
   let (mut web, _requests) = server(|request| {
      if request.contains("party") { (200, page("b", 50)) } else { (404, Value::Null) }
   });
   let mut reader = Reader::default();
   let mut read = |list: &List| {
      reader.read_page(generation, &mut own, &mut web, list);
      let shelf = current().unwrap();
      (reader.next(&shelf), shelf)
   };
   let (next, shelf) = read(&party);
   assert_eq!(next, Some((Duration::ZERO, party.clone())));
   assert_eq!(shelf.is_in(&party, "spotify:track:a"), Some(true), "already known");
   assert_eq!(shelf.is_in(&party, "spotify:track:b"), None);

   // Too many requests. Nothing is lost, and Discord's login goes on there.
   let (next, shelf) = read(&party);
   assert_eq!(next, Some((Duration::ZERO, party.clone())));
   assert_eq!(shelf.known.begun.unwrap().next, 50);
   let (_, shelf) = read(&party);
   assert!(["a", "b"].iter().all(|name| shelf.is_saved(&format!("spotify:track:{name}"))));
   assert_eq!(shelf.known.begun.unwrap().next, 100);
   assert_eq!(own_requests.try_iter().count(), 2);

   // It can't see this one, so that has to wait.
   read(&secret);
   assert!(reader.rest("party").unwrap().is_zero());
   assert!(reader.rest("secret").unwrap() > Duration::from_secs(50));
   stop();
}
