//! Which song comes first.

use std::{
   collections::HashSet,
   sync::atomic::{
      AtomicBool,
      Ordering,
   },
   time::Duration,
};

use serde_json::{
   Value,
   json,
};

use super::{
   super::{
      state::Song,
      tests::lock,
   },
   tests::{
      nobody,
      respond,
      server,
      until,
   },
   *,
};

#[test]
fn starts_with_a_random_song() {
   let party = Play {
      context: Some("spotify:playlist:party".to_owned()),
      tracks:  Vec::new(),
      length:  40,
      start:   None,
      since:   None,
   };
   let starts: HashSet<_> = (0..200)
      .map(|_| {
         let mut play = party.clone();
         play.shuffle();
         play.start.unwrap()
      })
      .collect();
   assert!(starts.len() > 20 && starts.iter().all(|&start| start < 40));

   // Without a playlist the songs themselves are mixed.
   let songs: Vec<_> = (0..60).map(|song| song.to_string()).collect();
   let mut liked = Play {
      context: None,
      tracks:  songs.clone(),
      length:  60,
      start:   None,
      since:   None,
   };
   liked.shuffle();
   assert_ne!(liked.tracks, songs);
   liked.tracks.sort_by_key(|song| song.parse::<u32>().unwrap());
   assert_eq!(liked.tracks, songs);

   // One specific song always starts itself.
   let mut one = Play { length: 0, ..party };
   one.shuffle();
   assert_eq!(one.start, None);
}

#[test]
fn plays_the_liked_songs_without_opening_them() {
   let _lock = lock();
   stop();
   let (web, requests) = server(respond);
   set_open(true);
   let generation = shared().generation;
   let thread = std::thread::spawn(move || worker::run(generation, web, nobody()));
   let shelf = until(|shelf| shelf.lists.ready().is_some());
   let liked = shelf.lists.ready().unwrap()[0].clone();
   play_own(0);
   let body = loop {
      let request = requests.recv_timeout(Duration::from_secs(10)).unwrap();
      if let Some(body) = request.strip_prefix("PUT /me/player/play ") {
         break body.to_owned();
      }
   };
   assert_eq!(body, r#"{"uris":["spotify:track:liked","spotify:track:too"]}"#);
   let song = Song {
      link: Some("spotify:track:liked".to_owned()),
      ..Song::default()
   };
   let shelf = current().unwrap();
   assert!(shelf.opened.is_none() && shelf.is_source(&liked, &song));
   play_link("spotify:track:liked".to_owned());
   assert!(!current().unwrap().is_source(&liked, &song), "only this song was wanted");
   stop();
   thread.join().unwrap();
}

#[test]
fn asks_whether_shuffle_is_on() {
   let _lock = lock();
   stop();
   let (web, requests) = server(|request| {
      static HAS_FAILED: AtomicBool = AtomicBool::new(false);
      match request {
         "GET /me/player" => (200, json!({ "shuffle_state": true })),
         // As if the playlist had become shorter.
         "PUT /me/player/play" if !HAS_FAILED.swap(true, Ordering::Relaxed) => (500, Value::Null),
         _ => respond(request),
      }
   });
   set_open(true);
   let generation = shared().generation;
   let thread = std::thread::spawn(move || worker::run(generation, web, nobody()));
   until(|shelf| shelf.lists.ready().is_some());
   shared().shelf.as_mut().unwrap().lists = {
      let party = List { count: Some(2), ..List::new(Kind::Playlist, "party", "party") };
      Load::Ready(vec![party])
   };
   play_own(0);
   let next = || loop {
      let request = requests.recv_timeout(Duration::from_secs(10)).unwrap();
      if let Some(body) = request.strip_prefix("PUT /me/player/play ") {
         return serde_json::from_str::<Value>(body).unwrap();
      }
   };
   assert!(next()["offset"]["position"].as_u64().unwrap() < 2);
   assert_eq!(next(), json!({ "context_uri": "spotify:playlist:party" }));
   stop();
   thread.join().unwrap();
}
