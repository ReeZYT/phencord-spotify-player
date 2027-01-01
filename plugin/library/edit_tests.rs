//! Adding and removing songs, also against the tiny web server.

use super::{
   super::{
      state::Song,
      tests::lock,
   },
   tests::{
      a_list,
      playlist,
      respond,
      server,
      until,
   },
   *,
};
use serde_json::{
   Value,
   json,
};

/// The same playlists as Discord sees, but they belong to us.
fn respond_to_owner(request: &str) -> (u16, Value) {
   match request.split_once('?').map_or(request, |(path, _)| path) {
      "GET /me" => (200, json!({ "id": "lukas-id" })),
      "GET /me/playlists" => {
         let mut mine = playlist("party");
         mine["owner"]["id"] = json!("lukas-id");
         (200, json!({ "items": [mine, playlist("friend")], "next": null }))
      },
      "PUT /me/library" => (200, Value::Null),
      "POST /playlists/party/items" => (201, json!({ "snapshot_id": "1" })),
      "DELETE /playlists/party/items" => (200, json!({ "snapshot_id": "2" })),
      _ => respond(request),
   }
}

#[test]
fn adds_and_removes_songs() {
   let _lock = lock();
   stop();
   let (web, _requests) = server(respond);
   let (own, requests) = server(respond_to_owner);
   set_open(true);
   let generation = shared().generation;
   let thread = std::thread::spawn(move || worker::run(generation, web, own));
   let titles = |shelf: &Shelf| shelf.tracks().iter().map(|track| track.title.clone()).collect::<Vec<_>>();
   let notice = |shelf: &Shelf| shelf.notice.as_ref().map(|notice| notice.text.clone());

   // The songs of our lists are read by themselves, but not the ones of others.
   let knows = |shelf: &Shelf| shelf.known.lists.contains_key("party") && shelf.known.lists.contains_key("");
   until(|shelf| shelf.lists.ready().is_some());
   open_own(0);
   let shelf = until(|shelf| titles(shelf) == ["liked", "too"] && knows(shelf));
   assert_eq!(shelf.known.lists.len(), 2);
   assert!(shelf.is_saved("spotify:track:a") && shelf.is_saved("spotify:track:liked"));
   assert!(!shelf.is_saved("spotify:track:x"));

   open_own(1);
   until(|shelf| titles(shelf) == ["a", "b"]);
   let song = Song {
      title: "liked".to_owned(),
      link: Some("spotify:track:liked".to_owned()),
      ..Song::default()
   };
   pick_playing(&song, None);
   let shelf = current().unwrap();
   let names = shelf.choices(shelf.picker.as_ref().unwrap());
   let names = names.map(|lists| lists.into_iter().map(|(_, list)| list.name.clone()).collect::<Vec<_>>());
   assert_eq!(names, [vec!["Liked Songs"], vec!["party"]]);
   toggle(1);
   save();
   let shelf = until(|shelf| titles(shelf) == ["a", "b", "liked"] && shelf.notice.is_some());
   assert_eq!(notice(&shelf).as_deref(), Some("Added to party"));

   // Twice is the same as nothing.
   pick_song(1, None);
   toggle(1);
   toggle(1);
   save();
   pick_song(1, None);
   toggle(1);
   toggle(0);
   save();
   let shelf = until(|shelf| notice(shelf).as_deref() == Some("Changes saved"));
   assert_eq!(titles(&shelf), ["a", "liked"]);

   let requests: Vec<_> = requests.try_iter().filter(|request| !request.starts_with("GET")).collect();
   assert_eq!(requests, [
      r#"POST /playlists/party/items {"uris":["spotify:track:liked"]}"#,
      "PUT /me/library?uris=spotify%3Atrack%3Ab",
      r#"DELETE /playlists/party/items {"items":[{"uri":"spotify:track:b"}]}"#,
   ]);
   stop();
   thread.join().unwrap();
}

#[test]
fn makes_a_playlist_for_a_song() {
   let _lock = lock();
   let (mut own, requests) = server(|request| {
      match request {
         "POST /me/playlists" => {
            let mut new = playlist("new");
            new["owner"]["id"] = json!("me");
            (201, new)
         },
         _ => (201, json!({ "snapshot_id": "1" })),
      }
   });
   show_for_tests(Shelf {
      lists: Load::Ready(vec![a_list(Kind::Liked, ""), a_list(Kind::Playlist, "old")]),
      ..Shelf::empty()
   });
   let song = Track::for_tests("a");
   let generation = shared().generation;
   edit::create(generation, &mut own, "Best of", std::slice::from_ref(&song));
   let shelf = current().unwrap();
   let ids: Vec<_> = shelf.lists.ready().unwrap().iter().map(|list| list.id.as_str()).collect();
   assert_eq!(ids, ["", "new", "old"]);
   assert!(shelf.is_saved(&song.uri));
   assert_eq!(requests.try_iter().collect::<Vec<_>>(), [
      r#"POST /me/playlists {"name":"Best of","public":false}"#,
      r#"POST /playlists/new/items {"uris":["spotify:track:a"]}"#,
   ]);
   stop();
}

#[test]
fn a_change_that_fails_changes_nothing_here() {
   let _lock = lock();
   let (mut own, _requests) = server(|_| (403, Value::Null));
   let party = a_list(Kind::Playlist, "party");
   show_for_tests(Shelf {
      opened: Some((party.clone(), Load::Ready(Tracks::default()))),
      ..Shelf::empty()
   });
   let generation = shared().generation;
   edit::save(generation, &mut own, &[Track::for_tests("a")], &[party]);
   let shelf = current().unwrap();
   assert!(shelf.tracks().is_empty());
   assert_eq!(shelf.notice.unwrap().text, "Spotify doesn't let you change this");
   stop();
}

#[test]
fn removes_the_version_that_is_in_the_playlist() {
   // Spotify plays another one if the saved one isn't available here.
   let answer = json!({ "items": [{ "item": {
      "type": "track", "uri": "spotify:track:here", "name": "Song", "duration_ms": 1,
      "linked_from": { "uri": "spotify:track:saved" },
   } }], "next": null });
   let tracks = answers::tracks(&answer, &a_list(Kind::Playlist, "a")).items;
   assert_eq!(tracks[0].uri, "spotify:track:here");
   let (mut own, requests) = server(|_| (200, Value::Null));
   own.remove(&a_list(Kind::Playlist, "a"), std::slice::from_ref(&tracks[0].saved_as)).unwrap();
   let expected = r#"DELETE /playlists/a/items {"items":[{"uri":"spotify:track:saved"}]}"#;
   assert_eq!(requests.recv().unwrap(), expected);
}
