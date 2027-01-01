use std::time::Duration;

use serde_json::{
   Value,
   json,
};

use super::{
   super::{
      super::tests::lock,
      tests::{
         a_list,
         playlist,
         server,
         until,
      },
      *,
   },
   *,
};

fn song(name: &str, artist: &str) -> Value {
   json!({
      "type": "track",
      "uri": format!("spotify:track:{name}"),
      "name": name,
      "artists": [{ "name": artist }],
      "album": { "id": "maps", "name": "Maps" },
   })
}

fn release(name: &str, date: &str) -> Value {
   json!({ "id": name, "name": name, "artists": [{ "name": "Somebody" }], "release_date": date })
}

fn respond(request: &str) -> (u16, Value) {
   let this_year = 1970 + now_ms() / MS_PER_YEAR;
   match request.split_once('?').map_or(request, |(path, _)| path) {
      "GET /me" => (200, json!({ "id": "lukas", "display_name": "Lukas" })),
      "GET /me/playlists" => {
         let mut weekly = playlist("weekly");
         weekly["owner"] = json!({ "id": "spotify", "display_name": "Spotify" });
         (200, json!({ "items": [playlist("party"), weekly, playlist("sleep")], "next": null }))
      },
      "GET /me/player/recently-played" => {
         let played = |name, from: &str| json!({ "track": song(name, "Somebody"), "context": { "uri": from } });
         (200, json!({ "items": [
            played("a", "spotify:playlist:sleep"),
            played("b", "spotify:playlist:sleep"),
            { "track": song("a", "Somebody"), "context": null },
         ] }))
      },
      "GET /me/top/artists" => {
         let artists = [json!({ "id": "1", "name": "Somebody" }), json!({ "id": "2", "name": "Nobody" })];
         (200, json!({ "items": artists }))
      },
      "GET /me/top/tracks" => (200, json!({ "items": [song("top", "Somebody")] })),
      "GET /recommendations" => (200, json!({ "tracks": [song("top", "Somebody"), song("new", "Else")] })),
      "GET /artists/1/albums" => {
         let new = [
            release("Old", "1999-01-01"),
            release("January", &format!("{this_year}-01-01")),
            release("June", &format!("{this_year}-06-01")),
            release("June", &format!("{this_year}-06-01")),
         ];
         (200, json!({ "items": new }))
      },
      _ => (404, Value::Null),
   }
}

fn names(shelf: &Shelf, part: Part) -> Vec<String> {
   let name = |item: &Item| match item {
      Item::Song(track) => track.title.clone(),
      Item::List(list) => list.name.clone(),
      Item::Search(words) => words.clone(),
   };
   shelf.home.items(part).iter().map(name).collect()
}

#[test]
fn loads_every_part() {
   let _lock = lock();
   stop();
   let (web, _requests) = server(respond);
   let (own, _own_requests) = server(respond);
   set_open(true);
   let generation = shared().generation;
   let thread = std::thread::spawn(move || worker::run(generation, web, own));
   let shelf = until(|shelf| !shelf.home.is_loading());
   assert_eq!(shelf.page(), Page::Home);
   assert_eq!(shelf.profile.as_ref().unwrap().name, "Lukas");
   assert_eq!(names(&shelf, Part::Tiles), ["sleep", "party", "weekly"]);
   assert_eq!(names(&shelf, Part::MadeForYou), ["weekly"]);
   assert_eq!(names(&shelf, Part::Recent), ["a", "b"]);
   assert_eq!(names(&shelf, Part::TopArtists), ["Somebody", "Nobody"]);
   assert_eq!(names(&shelf, Part::TopSongs), ["top"]);
   assert_eq!(names(&shelf, Part::Suggestions), ["new"], "without the ones that you know");
   assert_eq!(names(&shelf, Part::News), ["June", "January"]);

   play_item(place(1, 1));
   until(|shelf| shelf.notice.is_some());
   // From a card to the list and back.
   open_item(place(1, 0));
   let shelf = until(|shelf| shelf.page() == Page::Opened);
   assert_eq!(shelf.opened.unwrap().0.name, "sleep");
   go_home();
   assert_eq!(current().unwrap().page(), Page::Home);
   stop();
   thread.join().unwrap();
}

#[test]
fn only_loads_again_after_a_while() {
   let mut home = Home::default();
   home.load_if_old();
   assert!(home.is_loading());
   home.missing.clear();
   home.load_if_old();
   assert!(!home.is_loading());
   home.loaded_at = Instant::now().checked_sub(OLD + Duration::from_secs(1));
   // `None` if this PC was just turned on.
   home.load_if_old();
   assert!(home.is_loading());
}

#[test]
fn remembers_what_was_clicked_in_the_search() {
   let _lock = lock();
   let found = Found {
      tracks: vec![Track::for_tests("Wannsee")],
      lists:  vec![a_list(Kind::Playlist, "mix")],
      ..Found::default()
   };
   show_for_tests(Shelf {
      query: "a".to_owned(),
      found: Load::Ready(found),
      ..Shelf::empty()
   });
   play(Some(0));
   open_found(0);
   let recent = |shelf: Shelf| shelf.history.iter().filter_map(|item| match item {
      Item::Song(track) => Some(track.title.clone()),
      Item::List(list) => Some(list.name.clone()),
      Item::Search(words) => Some(format!("? {words}")),
   }).collect::<Vec<_>>();
   assert_eq!(recent(current().unwrap()), ["mix", "Wannsee"]);
   assert_eq!(current().unwrap().page(), Page::Opened);
   play(Some(0));
   show_recent();
   // It only lies over the list.
   assert!(covers_lists() && current().unwrap().page() == Page::Opened);
   // The one that was clicked comes to the top.
   let before = plays_for_tests();
   open_item(place(0, 1));
   assert_eq!(plays_for_tests(), before + 1);
   assert_eq!(recent(current().unwrap()), ["Wannsee", "mix"]);
   forget(Some(0));
   assert_eq!(recent(current().unwrap()), ["mix"]);
   assert!(leave_recent() && !leave_recent());
   show_recent();
   forget(None);
   assert!(recent(current().unwrap()).is_empty());
   assert!(leave_recent() && current().unwrap().page() == Page::Opened);

   // Nothing of this is clicked, so it remembers the words.
   for words in ["w", "wan", "wannsee"] {
      search(words);
      let found = Found { tracks: vec![Track::for_tests("Wannsee")], ..Found::default() };
      shared().shelf.as_mut().unwrap().found = Load::Ready(found);
   }
   search("");
   assert_eq!(recent(current().unwrap()), ["? wannsee"]);
   search("nothing");
   shared().shelf.as_mut().unwrap().found = Load::Ready(Found::default());
   set_open(false);
   assert_eq!(recent(last_shown().unwrap()), ["? wannsee"], "that has found nothing");
   stop();
}

#[test]
fn loads_the_covers_of_what_is_opened() {
   let _lock = lock();
   stop();
   let (web, _requests) = server(respond);
   let (own, _own_requests) = server(respond);
   // Nobody is there, so it's marked as failed.
   let url = "http://127.0.0.1:1/cover".to_owned();
   let song = Track {
      cover_url: Some(url.clone()),
      ..Track::for_tests("suggested")
   };
   show_for_tests(Shelf {
      opened: Some((a_list(Kind::Playlist, "mix"), Load::Ready(Tracks::default()))),
      home: Home::for_tests([(Part::Suggestions, vec![Item::Song(song)])]),
      ..Shelf::empty()
   });
   let generation = shared().generation;
   let thread = std::thread::spawn(move || worker::run(generation, web, own));
   std::thread::sleep(Duration::from_millis(200));
   assert!(current().unwrap().covers.is_empty(), "the home page can't be seen yet");
   go_home();
   wake_up();
   until(|shelf| shelf.covers.contains_key(&url));
   // The thread has to end first, or it could have tried it already.
   shared().generation += 1;
   wake_up();
   thread.join().unwrap();
   set_open(true);
   assert!(current().unwrap().covers.is_empty(), "it tries again");
   stop();
}
