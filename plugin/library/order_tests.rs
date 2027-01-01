//! Searching and sorting in an opened playlist.

use serde_json::{
   Value,
   json,
};

use super::{
   super::tests::lock,
   tests::{
      a_list,
      nobody,
      server,
      until,
   },
   *,
};

fn track(title: &str, artist: &str, added: &str, place: u64) -> Track {
   Track {
      artist: artist.to_owned(),
      added: added.to_owned(),
      place,
      ..Track::for_tests(title)
   }
}

fn party() -> Shelf {
   let items = vec![
      track("Mitternacht", "Zoé", "2026-01-02", 0),
      track("Älter", "Anna Blume", "2026-03-01", 1),
      track("zu spät", "Zoe", "2025-12-24", 2),
      track("Blau", "anna Blume", "2026-02-01", 3),
   ];
   let tracks = Tracks { items, ..Tracks::default() };
   Shelf {
      opened: Some((a_list(Kind::Playlist, "party"), Load::Ready(tracks))),
      ..Shelf::empty()
   }
}

fn titles(shelf: &Shelf) -> Vec<&str> {
   shelf.order().into_iter().map(|index| shelf.tracks()[index].title.as_str()).collect()
}

fn position(by: SortBy) -> u64 {
   SortBy::ALL.iter().position(|other| *other == by).unwrap() as u64
}

#[test]
fn sorts_like_a_person_would() {
   let _lock = lock();
   show_for_tests(party());
   let sorted = |by| {
      sort_by(position(by));
      titles(&current().unwrap()).into_iter().map(str::to_owned).collect::<Vec<_>>()
   };
   assert_eq!(sorted(SortBy::Title), ["Älter", "Blau", "Mitternacht", "zu spät"]);
   assert_eq!(sorted(SortBy::Title), ["zu spät", "Mitternacht", "Blau", "Älter"], "the other way round");
   assert_eq!(sorted(SortBy::Artist), ["Älter", "Blau", "Mitternacht", "zu spät"]);
   assert_eq!(sorted(SortBy::Added), ["Älter", "Blau", "Mitternacht", "zu spät"]);
   assert_eq!(sorted(SortBy::Playlist), ["Mitternacht", "Älter", "zu spät", "Blau"]);
   assert_eq!(sorted(SortBy::Playlist), ["Mitternacht", "Älter", "zu spät", "Blau"]);
   stop();
}

#[test]
fn finds_songs_by_any_of_their_words() {
   let _lock = lock();
   show_for_tests(party());
   assert!(type_in(Field::Songs) && !type_in(Field::Songs));
   let found = |words: &str| {
      search(words);
      let shelf = current().unwrap();
      assert_eq!((shelf.typed(), shelf.is_searching()), (words, false));
      titles(&shelf).into_iter().map(str::to_owned).collect::<Vec<_>>()
   };
   assert_eq!(found("ANNA"), ["Älter", "Blau"]);
   assert_eq!(found("zoe spat"), ["zu spät"]);
   assert!(found("nothing").is_empty());
   assert_eq!(found("").len(), 4);
   // The field at the top is another one.
   found("anna");
   assert!(type_in(Field::Search));
   search("hit");
   let shelf = current().unwrap();
   assert_eq!((shelf.query.as_str(), shelf.order.words.as_str()), ("hit", "anna"));
   stop();
}

#[test]
fn plays_in_the_order_that_is_shown() {
   let _lock = lock();
   show_for_tests(party());
   let last = || {
      let shared = shared();
      let play = |job: &Job| if let Job::Play(play) = job { Some(play.clone()) } else { None };
      shared.jobs.iter().rev().find_map(play).unwrap()
   };
   play(Some(1));
   assert_eq!(last().context.as_deref(), Some("spotify:playlist:party"));
   sort_by(position(SortBy::Title));
   play(Some(3));
   let play_now = last();
   assert_eq!(play_now.tracks, ["Blau", "Mitternacht", "zu spät"].map(|title| format!("spotify:track:{title}")));
   assert_eq!((play_now.context, play_now.length), (None, 0));
   // The list is still known as what plays.
   let song = super::super::state::Song {
      link: Some("spotify:track:Blau".to_owned()),
      ..Default::default()
   };
   let shelf = current().unwrap();
   assert!(shelf.is_source(&a_list(Kind::Playlist, "party"), &song));
   assert!(!shelf.is_source(&a_list(Kind::Playlist, "other"), &song));
   play(None);
   assert_eq!(last().tracks[0], "spotify:track:Älter");
   stop();
}

#[test]
fn loads_everything_before_it_can_sort() {
   let _lock = lock();
   stop();
   let (web, requests) = server(|request| {
      let page = |names: [&str; 2], offset: u64| {
         let song = |name: &str| {
            json!({ "added_at": name, "item": {
               "type": "track", "uri": format!("spotify:track:{name}"), "name": name, "duration_ms": 1,
            } })
         };
         let next = (offset < 100).then_some("https://api.spotify.com/next");
         (200, json!({ "items": names.map(song), "next": next, "offset": offset, "limit": 50, "total": 102 }))
      };
      match request {
         "GET /playlists/long/items?limit=50&offset=0" => page(["d", "a"], 0),
         "GET /playlists/long/items?limit=50&offset=50" => page(["f", "b"], 50),
         "GET /playlists/long/items?limit=50&offset=100" => page(["c", "e"], 100),
         _ => (404, Value::Null),
      }
   });
   set_open(true);
   let generation = shared().generation;
   shared().open_list(a_list(Kind::Playlist, "long"));
   let thread = std::thread::spawn(move || worker::run(generation, web, nobody()));
   until(|shelf| shelf.tracks().len() == 2);
   sort_by(position(SortBy::Title));
   let shelf = until(|shelf| shelf.tracks().len() == 6);
   assert_eq!(titles(&shelf), ["a", "b", "c", "d", "e", "f"]);
   let places: Vec<_> = shelf.tracks().iter().map(|track| track.place).collect();
   assert_eq!(places, [0, 1, 50, 51, 100, 101]);
   let pages = requests.try_iter().filter(|request| request.starts_with("GET /playlists/long")).count();
   assert_eq!(pages, 3);
   stop();
   thread.join().unwrap();
}

#[test]
fn an_album_has_only_one_order() {
   let mut shelf = party();
   shelf.order.by = SortBy::Title;
   assert!(shelf.is_sorted());
   shelf.opened = shelf.opened.map(|(_, tracks)| (a_list(Kind::Album, "maps"), tracks));
   assert!(!shelf.can_sort() && shelf.order() == [0, 1, 2, 3]);
}
