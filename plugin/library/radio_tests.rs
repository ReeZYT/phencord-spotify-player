//! Opening the radio of a song and playing it.

use serde_json::{
   Value,
   json,
};

use super::{
   super::{
      state::Song,
      tests::lock,
   },
   suggester::Suggester,
   tests::server,
   *,
};

fn song(title: &str) -> Value {
   json!({
      "uri": format!("spotify:track:{title}"),
      "name": title,
      "artists": [{ "name": "Somebody" }],
      "album": { "id": "maps", "name": "Maps", "images": [{ "url": "https://i.scdn.co/image/1", "width": 300 }] },
   })
}

fn respond(request: &str) -> (u16, Value) {
   match request.split_once('?').map_or(request, |(path, _)| path) {
      "GET /tracks/hit" => (200, song("hit")),
      // The song itself and doubles aren't needed.
      "GET /recommendations" => (200, json!({ "tracks": [song("a"), song("hit"), song("b"), song("a")] })),
      _ => (404, Value::Null),
   }
}

fn only_the_artist(request: &str) -> (u16, Value) {
   match request.split_once('?').map_or(request, |(path, _)| path) {
      "GET /search" => (200, json!({ "tracks": { "items": [song("other")], "next": null } })),
      "GET /recommendations" => (404, Value::Null),
      _ => respond(request),
   }
}

/// Clicks it in the menu of the song that plays.
fn open() {
   let playing = Song {
      title: "hit".to_owned(),
      artist: "Somebody".to_owned(),
      link: Some("spotify:track:hit".to_owned()),
      ..Song::default()
   };
   open_menu(Target::Playing(&playing), |_| None);
   assert_eq!(choose(Choice::Radio), None);
}

/// Does what the thread would do.
fn load(respond: fn(&str) -> (u16, Value)) -> Vec<String> {
   let generation = {
      let mut shared = shared();
      let job = shared.jobs.pop_front();
      assert!(matches!(job, Some(Job::LoadTracks { list, .. }) if list.kind == Kind::Radio));
      shared.generation
   };
   let list = current().unwrap().opened.unwrap().0;
   let (mut web, requests) = server(respond);
   let (mut own, _) = server(|_| (404, Value::Null));
   radio::load(generation, &mut web, &mut own, &mut Suggester::default(), &list);
   requests.try_iter().collect()
}

fn titles() -> Vec<String> {
   current().unwrap().tracks().iter().map(|track| track.title.clone()).collect()
}

#[test]
fn a_song_has_a_radio() {
   let _lock = lock();
   show_for_tests(Shelf::empty());
   open();
   let shelf = current().unwrap();
   assert_eq!(shelf.opened.as_ref().unwrap().0.title(), "hit Radio");
   assert_eq!(titles(), ["hit"], "it's there right away");
   let requests = load(respond);
   assert_eq!(requests, ["GET /tracks/hit", "GET /recommendations?seed_tracks=hit&limit=100"]);
   assert_eq!(titles(), ["hit", "a", "b"]);
   let list = current().unwrap().opened.unwrap().0;
   assert!(list.count == Some(3) && list.cover_url.is_some());

   // Spotify has no link for it, so it gets the songs.
   let play = |index| {
      super::play(index);
      let job = shared().jobs.pop_back();
      let Some(Job::Play(play)) = job else {
         panic!("nothing plays");
      };
      assert_eq!(play.context, None);
      play.tracks
   };
   assert_eq!(play(None), ["spotify:track:hit", "spotify:track:a", "spotify:track:b"]);
   assert_eq!(play(Some(1)), ["spotify:track:a", "spotify:track:b"]);
   let song = Song {
      link: Some("spotify:track:b".to_owned()),
      ..Song::default()
   };
   assert!(current().unwrap().is_source(&list, &song), "it has the button for pause then");
   stop();
}

#[test]
fn the_radio_can_be_tried_again() {
   let _lock = lock();
   show_for_tests(Shelf::empty());
   open();
   load(|_| (500, Value::Null));
   assert!(matches!(current().unwrap().opened, Some((_, Load::Failed(_)))));
   let list = current().unwrap().opened.unwrap().0;
   shared().open_list(list);
   // Without recommendations it's more from the same artist.
   load(only_the_artist);
   assert_eq!(titles(), ["hit", "other"]);
   stop();
}
