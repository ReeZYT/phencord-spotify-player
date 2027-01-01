//! Moving songs, and changing whole playlists.

use serde_json::{
   Value,
   json,
};

use super::{
   super::tests::lock,
   contents::Contents,
   tests::{
      a_list,
      server,
   },
   *,
};

/// A playlist with these songs. There are more if `total` says so.
fn party(titles: &[&str], total: u64) -> Shelf {
   let list = List {
      version: "1".to_owned(),
      ..a_list(Kind::Playlist, "party")
   };
   let mut shelf = Shelf {
      lists: Load::Ready(vec![a_list(Kind::Liked, ""), list.clone()]),
      opened: Some((
         list,
         Load::Ready(Tracks {
            next: (total > titles.len() as u64).then_some(titles.len() as u64),
            total: Some(total),
            ..Tracks::for_tests(titles)
         }),
      )),
      ..Shelf::empty()
   }
   .owned_by_me();
   let contents = Contents {
      version: "1".to_owned(),
      ..Contents::default()
   };
   shelf.known.lists.insert("party".to_owned(), contents);
   shelf
}

fn songs() -> Vec<(String, u64)> {
   current().unwrap().tracks().iter().map(|track| (track.title.clone(), track.place)).collect()
}

fn titles() -> String {
   let songs = songs();
   assert!(songs.iter().zip(0..).all(|((_, place), index)| *place == index), "{songs:?}");
   songs.into_iter().map(|(title, _)| title).collect()
}

fn take_job() -> Option<Job> {
   shared().jobs.pop_back()
}

/// As the thread would do it.
fn run(own: &mut web::Web, job: Option<Job>) {
   let generation = shared().generation;
   match job {
      Some(Job::Move { list, track, before, count }) => {
         arrange::move_song(generation, own, &list, &track, before, count);
      },
      Some(Job::Rename { list, name }) => name::rename(generation, own, &list, &name),
      Some(Job::Delete(list)) => dialog::delete(generation, own, &list),
      job => panic!("{job:?}"),
   }
}

fn notice() -> String {
   current().unwrap().notice.unwrap().text
}

#[test]
fn a_song_goes_where_it_was_dropped() {
   let _lock = lock();
   show_for_tests(party(&["a", "b", "c", "d"], 4));
   drop_songs(&[0], 3);
   assert_eq!(titles(), "bcad");
   drop_songs(&[3], 1);
   assert_eq!(titles(), "bdca");
   drop_songs(&[1], 9);
   assert_eq!(titles(), "bcad");
   assert_eq!(edits_for_tests(), 3);
   // Next to itself is where it is already.
   drop_songs(&[1], 1);
   drop_songs(&[1], 2);
   assert_eq!((titles().as_str(), edits_for_tests()), ("bcad", 3));

   // Nobody would know where it goes while they are sorted.
   sort_by(1);
   drop_songs(&[0], 3);
   assert_eq!(edits_for_tests(), 3);
   stop();
}

#[test]
fn the_menu_moves_a_song_to_the_start_and_the_end() {
   let _lock = lock();
   show_for_tests(party(&["a", "b", "c"], 9));
   let has = |index, choice| {
      open_menu(Target::Shown(index), |_| None);
      let shelf = current().unwrap();
      shelf.has_choice(shelf.menu.as_ref().unwrap(), choice)
   };
   assert!(!has(0, Choice::Top) && has(0, Choice::End) && has(2, Choice::Top));
   choose(Choice::Top);
   assert_eq!(titles(), "cab");
   assert!(has(1, Choice::End));
   choose(Choice::End);
   // It's behind the ones that aren't loaded yet, and those moved up.
   assert_eq!(titles(), "cb");
   assert_eq!(current().unwrap().opened.unwrap().1.ready().unwrap().next, Some(2));
   assert!(matches!(take_job(), Some(Job::Move { before: 9, count: 9, .. })));
   stop();
}

fn answer(request: &str) -> (u16, Value) {
   match request.split_once('?').map_or(request, |(path, _)| path) {
      "GET /playlists/party/items" => {
         let song = json!({ "type": "track", "uri": "spotify:track:a", "name": "a" });
         (200, json!({ "items": [{ "item": song }], "total": 3 }))
      },
      "PUT /playlists/party/items" => (200, json!({ "snapshot_id": "2" })),
      "PUT /playlists/party" | "DELETE /me/library" => (200, Value::Null),
      "GET /playlists/party" => (200, json!({ "snapshot_id": "3" })),
      _ => (404, Value::Null),
   }
}

#[test]
fn tells_spotify_where_the_song_goes() {
   let _lock = lock();
   let (mut own, requests) = server(answer);
   show_for_tests(party(&["a", "b", "c"], 3));
   drop_songs(&[0], 2);
   run(&mut own, take_job());
   drop_songs(&[0], 3);
   run(&mut own, take_job());
   assert_eq!(titles(), "acb");
   let requests: Vec<_> = requests.try_iter().collect();
   assert!(requests[0].starts_with("GET /playlists/party/items?limit=1&offset=0&fields=total"), "{requests:?}");
   // It doesn't have to look a second time.
   assert_eq!(requests[1..], [
      r#"PUT /playlists/party/items {"insert_before":2,"range_start":0}"#,
      r#"PUT /playlists/party/items {"insert_before":3,"range_start":0}"#,
   ]);
   // The same songs are in it, so nobody has to read them again.
   let shelf = current().unwrap();
   assert_eq!(shelf.known.lists["party"].version, "2");
   assert_eq!(shelf.lists.ready().unwrap()[1].version, "2");
   stop();
}

#[test]
fn never_moves_another_song() {
   let _lock = lock();
   let (mut own, requests) = server(answer);
   // Spotify has "a" there.
   show_for_tests(party(&["b", "a", "c"], 3));
   drop_songs(&[0], 3);
   run(&mut own, take_job());
   assert!(requests.try_iter().all(|request| request.starts_with("GET")));
   assert_eq!(notice(), "Somebody has changed this playlist, try it again");
   assert!(matches!(current().unwrap().opened, Some((_, Load::Loading))), "it's loaded again");

   // The same if there are more songs than we know.
   show_for_tests(party(&["a", "b"], 2));
   drop_songs(&[0], 2);
   run(&mut own, take_job());
   assert!(requests.try_iter().all(|request| request.starts_with("GET")));
   stop();
}

#[test]
fn takes_it_back_if_spotify_says_no() {
   let _lock = lock();
   let (mut own, _requests) = server(|_| (429, Value::Null));
   show_for_tests(party(&["a", "b", "c", "d"], 4));
   for (index, gap) in [(0, 3), (3, 1)] {
      drop_songs(&[index], gap);
      assert_ne!(titles(), "abcd");
      run(&mut own, take_job());
      assert_eq!(titles(), "abcd");
   }
   // Not if others have moved too.
   drop_songs(&[0], 3);
   let first = take_job();
   drop_songs(&[0], 3);
   run(&mut own, first);
   let shelf = current().unwrap();
   assert!(matches!(shelf.opened, Some((_, Load::Loading))) && edits_for_tests() == 0);
   stop();
}

#[test]
fn renames_and_deletes_a_playlist() {
   let _lock = lock();
   let (mut own, requests) = server(answer);
   show_for_tests(party(&["a"], 1));
   // The liked songs can't be changed like that.
   open_dialog(Step::Menu, ListTarget::Own(0), |_| None);
   let shelf = current().unwrap();
   let list = shelf.dialog.as_ref().unwrap().list.clone();
   assert!(!shelf.has_list_choice(&list, ListChoice::Rename) && shelf.has_list_choice(&list, ListChoice::Pin));

   open_dialog(Step::Menu, ListTarget::Own(1), |_| None);
   change_name();
   assert_eq!(current().unwrap().typed(), "party");
   search("  Sommer ");
   save_name();
   assert_eq!(current().unwrap().opened.unwrap().0.name, "Sommer", "it doesn't wait for Spotify");
   run(&mut own, take_job());
   let shelf = current().unwrap();
   assert_eq!(notice(), "It's called Sommer now");
   assert_eq!([&shelf.lists.ready().unwrap()[1].name, &shelf.opened.as_ref().unwrap().0.name], ["Sommer"; 2]);
   assert_eq!(shelf.known.lists["party"].version, "3");

   // Without another name there is nothing to do.
   change_name();
   save_name();
   assert_eq!(take_job(), None);

   open_dialog(Step::Menu, ListTarget::Opened, |_| None);
   ask();
   confirm();
   run(&mut own, take_job());
   let shelf = current().unwrap();
   assert_eq!(shelf.lists.ready().unwrap().len(), 1);
   assert!(shelf.opened.is_none() && !shelf.known.lists.contains_key("party"));
   assert_eq!(requests.try_iter().collect::<Vec<_>>(), [
      r#"PUT /playlists/party {"name":"Sommer"}"#,
      "GET /playlists/party?fields=snapshot_id",
      "DELETE /me/library?uris=spotify%3Aplaylist%3Aparty",
   ]);
   stop();
}

#[test]
fn the_old_name_is_back_if_spotify_says_no() {
   let _lock = lock();
   let (mut own, _requests) = server(|_| (429, Value::Null));
   show_for_tests(party(&["a"], 1));
   change_name();
   search("Sommer");
   save_name();
   run(&mut own, take_job());
   let shelf = current().unwrap();
   assert_eq!([&shelf.lists.ready().unwrap()[1].name, &shelf.opened.as_ref().unwrap().0.name], ["party"; 2]);
   stop();
}

#[test]
fn removing_a_song_closes_the_gap() {
   let _lock = lock();
   show_for_tests(party(&["a", "b", "a", "c"], 4));
   let list = a_list(Kind::Playlist, "party");
   let change = |title, removed: Option<&str>| {
      let mut shared = shared();
      shared.shelf.as_mut().unwrap().song_changed(&list, &Track::for_tests(title), removed, None);
   };
   change("a", Some("spotify:track:a"));
   assert_eq!(titles(), "bc");
   change("d", None);
   assert_eq!(titles(), "bcd");
   assert_eq!(current().unwrap().opened.unwrap().1.ready().unwrap().total, Some(3));
   stop();
}
