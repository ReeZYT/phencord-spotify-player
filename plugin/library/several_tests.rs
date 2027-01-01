//! Everything that works with more than one song: marked ones, all of the liked songs, and
//! the lists that are loaded page by page.

use serde_json::{
   Value,
   json,
};

use super::{
   super::tests::lock,
   contents::Contents,
   job::Liked,
   tests::{
      a_list,
      playlist,
      server,
      track,
   },
   *,
};

fn song(name: &str) -> Track {
   Track::for_tests(name)
}

fn take_job() -> Option<Job> {
   shared().jobs.pop_back()
}

fn notice() -> String {
   current().unwrap().notice.unwrap().text
}

fn titles() -> String {
   current().unwrap().tracks().iter().map(|track| track.title.clone()).collect()
}

/// Your playlist "party" is open. It has the songs `a` to `e`, and "sleep" has only `b`.
fn party() -> Shelf {
   let party = a_list(Kind::Playlist, "party");
   let sleep = a_list(Kind::Playlist, "sleep");
   let mut shelf = Shelf {
      lists: Load::Ready(vec![a_list(Kind::Liked, ""), party.clone(), sleep]),
      opened: Some((party, Load::Ready(Tracks::for_tests(&["a", "b", "c", "d", "e"])))),
      ..Shelf::empty()
   }
   .owned_by_me();
   let links = |names: &[&str]| {
      let links = names.iter().map(|name| (song(name).uri, song(name).saved_as)).collect();
      Contents {
         songs: std::sync::Arc::new(links),
         ..Contents::default()
      }
   };
   shelf.known.lists.insert("party".to_owned(), links(&["a", "b", "c", "d", "e"]));
   shelf.known.lists.insert("sleep".to_owned(), links(&["b"]));
   shelf
}

#[test]
fn drags_marked_songs_to_another_playlist() {
   let _lock = lock();
   show_for_tests(party());
   mark(0, false, false);
   mark(2, false, true);
   let marked = current().unwrap().with_marked(1);
   assert_eq!(marked, [0, 1, 2]);
   // The liked songs at the top take them as well, other people's playlists don't.
   assert!(current().unwrap().takes_songs(0).is_some() && current().unwrap().takes_songs(9).is_none());
   drop_on_list(&marked, 2);
   let Some(Job::Add { tracks, list }) = take_job() else {
      panic!("nothing was added");
   };
   assert_eq!((tracks.len(), list.id.as_str()), (3, "sleep"));

   let (mut own, requests) = server(|_| (201, json!({ "snapshot_id": "2" })));
   let generation = shared().generation;
   edit::add(generation, &mut own, &tracks, &list);
   let sent = r#"POST /playlists/sleep/items {"uris":["spotify:track:a","spotify:track:c"]}"#;
   assert_eq!(requests.try_iter().collect::<Vec<_>>(), [sent], "one of them was there already");
   assert_eq!(notice(), "Added to sleep");
   edit::add(generation, &mut own, &tracks, &list);
   assert_eq!((notice().as_str(), requests.try_iter().count()), ("Already in sleep", 0));
   stop();
}

#[test]
fn removes_and_queues_marked_songs() {
   let _lock = lock();
   show_for_tests(party());
   mark(1, false, false);
   mark(3, true, false);
   open_menu(Target::Shown(1), |_| None);
   choose(Choice::Remove);
   let Some(Job::Remove { tracks, list }) = take_job() else {
      panic!("nothing was removed");
   };
   let (mut own, requests) = server(|request| {
      if request.starts_with("POST") { (204, Value::Null) } else { (200, json!({ "snapshot_id": "2" })) }
   });
   let generation = shared().generation;
   edit::remove(generation, &mut own, &tracks, &list);
   let sent = r#"DELETE /playlists/party/items {"items":[{"uri":"spotify:track:b"},{"uri":"spotify:track:d"}]}"#;
   assert_eq!(requests.try_iter().collect::<Vec<_>>(), [sent]);
   let shelf = current().unwrap();
   assert_eq!((titles().as_str(), shelf.marked.count()), ("ace", 0));
   assert!(shelf.tracks().iter().zip(0..).all(|(track, place)| track.place == place));

   mark_all();
   open_menu(Target::Shown(0), |_| None);
   choose(Choice::Queue);
   assert!(matches!(take_job(), Some(Job::Queue(tracks)) if tracks.len() == 3));
   stop();
}

#[test]
fn moves_marked_songs_together() {
   let _lock = lock();
   show_for_tests(party());
   drop_songs(&[0, 3], 2);
   assert_eq!(titles(), "badce");
   stop();
   show_for_tests(party());
   drop_songs(&[1, 2], 5);
   assert_eq!(titles(), "adebc");
   stop();
}

#[test]
fn plays_all_liked_songs_by_their_link() {
   let _lock = lock();
   liked::forget_for_tests();
   show_for_tests(party());
   let (mut web, requests) = server(|request| {
      match request {
         "GET /me/player" => {
            (200, json!({ "is_playing": true, "context": { "uri": "spotify:user:me:collection" } }))
         },
         _ => (204, Value::Null),
      }
   });
   let (mut own, _own_requests) = server(|_| (404, Value::Null));
   let play = Play {
      liked: Some(Liked {
         list: a_list(Kind::Liked, ""),
         me: "me".to_owned(),
         is_one: false,
      }),
      ..Play::default()
   };
   worker::play_it(&mut web, &mut own, &play).unwrap();
   let sent = requests.try_iter().filter(|request| request.starts_with("PUT")).collect::<Vec<_>>();
   assert_eq!(sent, [r#"PUT /me/player/play {"context_uri":"spotify:user:me:collection"}"#]);
   liked::forget_for_tests();
   stop();
}

#[test]
fn sends_many_liked_songs_if_the_link_does_nothing() {
   let _lock = lock();
   liked::forget_for_tests();
   show_for_tests(party());
   let (mut web, requests) = server(|request| {
      if let Some(offset) = request.strip_prefix("GET /me/tracks?").and_then(|rest| rest.split_once("offset=")) {
         let offset: u64 = offset.1.split('&').next().unwrap().parse().unwrap();
         let items: Vec<_> = (offset..offset + 50).map(|n| json!({ "track": track(&n.to_string()) })).collect();
         return (200, json!({ "items": items, "next": "more", "offset": offset, "limit": 50, "total": 1000 }));
      }
      match request {
         "GET /me/player" => (200, json!({ "is_playing": false, "context": null })),
         _ => (204, Value::Null),
      }
   });
   let (mut own, _own_requests) = server(|_| (404, Value::Null));
   let play = Play {
      liked: Some(Liked {
         list: a_list(Kind::Liked, ""),
         me: "me".to_owned(),
         is_one: false,
      }),
      ..Play::default()
   };
   worker::play_it(&mut web, &mut own, &play).unwrap();
   let sent = requests.try_iter().filter(|request| request.starts_with("PUT")).collect::<Vec<_>>();
   assert_eq!(sent.len(), 2);
   let body: Value = serde_json::from_str(sent[1].strip_prefix("PUT /me/player/play ").unwrap()).unwrap();
   assert_eq!(body["uris"].as_array().unwrap().len(), MAX_SONGS);
   // It doesn't try the link again.
   worker::play_it(&mut web, &mut own, &play).unwrap();
   let sent = requests.try_iter().filter(|request| request.starts_with("PUT")).count();
   assert_eq!(sent, 1);
   liked::forget_for_tests();
   stop();
}

#[test]
fn changes_who_can_see_a_playlist_and_what_it_says() {
   let _lock = lock();
   show_for_tests(party());
   open_dialog(Step::Menu, ListTarget::Opened, |_| None);
   change_details();
   assert_eq!(current().unwrap().field(), Field::About);
   search("  For   friday ");
   choose_visibility(true);
   save_details();
   let Some(Job::Describe { list, about, is_public }) = take_job() else {
      panic!("nothing has changed");
   };
   let (mut own, requests) = server(|_| (200, Value::Null));
   let generation = shared().generation;
   details::describe(generation, &mut own, &list, &about, is_public);
   let sent = requests.try_iter().collect::<Vec<_>>();
   assert_eq!(sent.len(), 1);
   let body: Value = serde_json::from_str(sent[0].strip_prefix("PUT /playlists/party ").unwrap()).unwrap();
   assert_eq!((&body["description"], &body["public"]), (&json!("For friday"), &json!(true)));
   let shelf = current().unwrap();
   let opened = &shelf.opened.as_ref().unwrap().0;
   assert_eq!((opened.about.as_str(), opened.is_public), ("For friday", Some(true)));
   assert_eq!(shelf.lists.ready().unwrap()[1].about, "For friday");
   stop();
}

#[test]
fn an_empty_playlist_is_opened_right_away() {
   let _lock = lock();
   show_for_tests(party());
   create_empty();
   let Some(Job::Create { name, tracks }) = take_job() else {
      panic!("there is no new playlist");
   };
   assert!(tracks.is_empty() && !name.is_empty());
   let (mut own, requests) = server(|_| {
      let mut new = playlist("new");
      new["owner"]["id"] = json!("me");
      (201, new)
   });
   let generation = shared().generation;
   edit::create(generation, &mut own, &name, &tracks);
   assert_eq!(requests.try_iter().count(), 1, "there is nothing to add");
   let shelf = current().unwrap();
   assert_eq!(shelf.opened.unwrap().0.id, "new");
   assert_eq!(shelf.lists.ready().unwrap()[1].id, "new");
   stop();
}

#[test]
fn finds_lists_on_the_left_by_their_name() {
   let _lock = lock();
   show_for_tests(party());
   let names = || {
      let shelf = current().unwrap();
      let lists = shelf.own().ready().unwrap().clone();
      shelf.own_order().into_iter().map(|index| lists[index].name.clone()).collect::<Vec<_>>()
   };
   assert_eq!(names().len(), 3);
   assert!(type_in(Field::Library));
   search("EE");
   assert_eq!(names(), ["sleep"]);
   // The songs go into the list that is shown in this row.
   drop_on_list(&[0], 0);
   assert!(matches!(take_job(), Some(Job::Add { list, .. }) if list.id == "sleep"));
   type_in(Field::Search);
   assert_eq!((names().len(), current().unwrap().query.as_str()), (1, ""));
   stop();
}
