//! Albums, artists, the queue and the menu, also against the tiny web server.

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
      respond,
      server,
      until,
   },
   *,
};

fn album(name: &str) -> Value {
   json!({ "id": name, "name": name, "artists": [{ "name": "Somebody" }], "images": [], "total_tracks": 9 })
}

fn artist(name: &str) -> Value {
   json!({ "id": name, "name": name, "images": [] })
}

fn track(name: &str) -> Value {
   json!({
      "type": "track",
      "uri": format!("spotify:track:{name}"),
      "name": name,
      "duration_ms": 200_000,
      "artists": [artist("Somebody")],
      "album": album("maps"),
   })
}

fn respond_with_more(request: &str) -> (u16, Value) {
   match request.split_once('?').map_or(request, |(path, _)| path) {
      "GET /me/albums" => (200, json!({ "items": [{ "album": album("saved") }], "next": null })),
      "GET /me/following" if request.contains("after=1") => {
         (200, json!({ "artists": { "items": [artist("Second")], "cursors": { "after": null } } }))
      },
      "GET /me/following" => {
         (200, json!({ "artists": { "items": [artist("First")], "cursors": { "after": "1" } } }))
      },
      "GET /tracks/hit" => (200, track("hit")),
      "GET /artists/Somebody" => (200, artist("Somebody")),
      "GET /artists/Somebody/albums" => {
         let names: &[&str] = match request {
            _ if request.contains("include_groups=album") => &["maps"],
            _ if request.contains("include_groups=single") => &["one", "two"],
            _ => &[],
         };
         (200, json!({ "items": names.iter().map(|name| album(name)).collect::<Vec<_>>(), "next": null }))
      },
      "GET /search" => (200, json!({ "tracks": { "items": [track("hit")], "next": null } })),
      "GET /me/player/queue" => (200, json!({ "queue": [track("next"), track("later")] })),
      "GET /me/player/recently-played" => {
         let entries = ["old", "old", "older"].map(|name| json!({ "track": track(name) }));
         (200, json!({ "items": entries }))
      },
      "POST /me/player/queue" => (204, Value::Null),
      _ => respond(request),
   }
}

#[test]
fn shows_albums_artists_and_the_queue() {
   let _lock = lock();
   stop();
   let (web, requests) = server(respond_with_more);
   let (own, _) = server(respond_with_more);
   set_open(true);
   let generation = shared().generation;
   let thread = std::thread::spawn(move || worker::run(generation, web, own));
   let names = |lists: &[List]| lists.iter().map(|list| list.name.clone()).collect::<Vec<_>>();
   let titles = |shelf: &Shelf| shelf.tracks().iter().map(|track| track.title.clone()).collect::<Vec<_>>();

   filter_own(1);
   until(|shelf| shelf.own().ready().is_some_and(|lists| names(lists) == ["saved"]));
   filter_own(2);
   until(|shelf| shelf.own().ready().is_some_and(|lists| names(lists) == ["First", "Second"]));

   let song = Song {
      title: "hit".to_owned(),
      link: Some("spotify:track:hit".to_owned()),
      ..Song::default()
   };
   // From the menu of a song to the artist and to one of the albums.
   open_menu(Target::Playing(&song), |_| None);
   assert_eq!(choose(Choice::Artist), None);
   let shelf = until(|shelf| names(&shelf.results().into_iter().cloned().collect::<Vec<_>>()) == ["maps", "one", "two"]);
   assert_eq!(titles(&shelf), ["hit"]);
   play(Some(0));
   play(None);
   open_found(0);
   until(|shelf| shelf.opened.as_ref().is_some_and(|(list, _)| list.name == "maps"));

   show_side(2);
   follow(Some(&song));
   follow(Some(&song));
   let shelf = until(|shelf| shelf.queue.ready().is_some());
   let queue: Vec<_> = shelf.queue.ready().unwrap().tracks().map(|track| track.title.clone()).collect();
   assert_eq!(queue, ["next", "later", "old", "older"]);
   play_queued(1, Some("spotify:playlist:party".to_owned()));
   play_queued(2, Some("spotify:playlist:party".to_owned()));
   open_menu(Target::Queued(0), |_| None);
   assert_eq!(choose(Choice::Queue), None);
   until(|shelf| shelf.notice.as_ref().is_some_and(|notice| notice.text == "Added to queue"));
   open_menu(Target::Queued(0), |_| None);
   let link = "https://open.spotify.com/track/next".to_owned();
   assert_eq!(choose(Choice::Copy), Some(link));

   let requests: Vec<_> = requests.try_iter().collect();
   let asked = requests.iter().filter(|request| request.starts_with("GET /me/player/queue"));
   assert_eq!(asked.count(), 1, "only once for every song");
   let clicks: Vec<_> = requests.iter().filter(|request| !request.starts_with("GET")).collect();
   assert_eq!(clicks, [
      r#"PUT /me/player/play {"uris":["spotify:track:hit"]}"#,
      r#"PUT /me/player/play {"context_uri":"spotify:artist:Somebody"}"#,
      r#"PUT /me/player/play {"context_uri":"spotify:playlist:party","offset":{"uri":"spotify:track:later"}}"#,
      r#"PUT /me/player/play {"uris":["spotify:track:old"]}"#,
      "POST /me/player/queue?uri=spotify%3Atrack%3Anext",
   ]);
   stop();
   thread.join().unwrap();
}
