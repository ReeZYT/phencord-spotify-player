//! Podcasts, also against the tiny web server.

use serde_json::{
   Value,
   json,
};

use super::{
   super::tests::lock,
   tests::{
      respond,
      server,
      until,
   },
   *,
};

fn episode(name: &str, heard_ms: u64, is_finished: bool) -> Value {
   json!({
      "type": "episode",
      "uri": format!("spotify:episode:{name}"),
      "name": name,
      "duration_ms": 600_000,
      "release_date": "2026-12-30",
      "images": [],
      "resume_point": { "resume_position_ms": heard_ms, "fully_played": is_finished },
   })
}

fn respond_with_podcasts(request: &str) -> (u16, Value) {
   match request.split_once('?').map_or(request, |(path, _)| path) {
      "GET /me" => (200, json!({ "id": "me" })),
      "GET /me/shows" => {
         let show = json!({ "id": "news", "name": "News", "publisher": "Radio", "images": [], "total_episodes": 3 });
         (200, json!({ "items": [{ "show": show }], "next": null }))
      },
      "GET /shows/news/episodes" => {
         let episodes = [episode("new", 0, false), episode("started", 240_000, false), episode("old", 600_000, true)];
         (200, json!({ "items": episodes, "next": null }))
      },
      "GET /me/library/contains" => (200, json!([true])),
      _ => respond(request),
   }
}

#[test]
fn plays_podcasts_from_where_you_stopped() {
   let _lock = lock();
   stop();
   let (web, requests) = server(respond);
   let (own, _own_requests) = server(respond_with_podcasts);
   set_open(true);
   let generation = shared().generation;
   let thread = std::thread::spawn(move || worker::run(generation, web, own));
   until(|shelf| shelf.lists.ready().is_some());
   filter_own(3);
   let shelf = until(|shelf| shelf.own().ready().is_some_and(|lists| !lists.is_empty()));
   let show = shelf.own().ready().unwrap()[0].clone();
   assert_eq!((show.kind, show.by.as_str(), show.count), (Kind::Show, "Radio", Some(3)));

   open_own(0);
   let shelf = until(|shelf| shelf.tracks().len() == 3 && shelf.is_kept(&show) == Some(true));
   assert_eq!((shelf.tracks()[0].artist.as_str(), shelf.tracks()[0].title.as_str()), ("News", "new"));
   for index in 0..3 {
      play(Some(index));
   }
   play(None);
   let mut played = Vec::new();
   while played.len() < 4 {
      let request = requests.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
      if let Some(body) = request.strip_prefix("PUT /me/player/play ") {
         played.push(serde_json::from_str::<Value>(body).unwrap());
      }
   }
   let from = |name: &str| json!({ "context_uri": "spotify:show:news", "offset": { "uri": format!("spotify:episode:{name}") } });
   let mut started = from("started");
   started["position_ms"] = json!(240_000);
   assert_eq!(played, [from("new"), started, from("old"), json!({ "context_uri": "spotify:show:news" })]);
   stop();
   thread.join().unwrap();
}
