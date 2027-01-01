//! Runs against a tiny web server instead of Spotify.

use std::{
   io::{
      BufRead as _,
      BufReader,
      Read as _,
      Write as _,
   },
   net::TcpListener,
   sync::mpsc::{
      Receiver,
      channel,
   },
   time::{
      Duration,
      Instant,
   },
};

use serde_json::{
   Value,
   json,
};

use super::{
   super::{
      source::Login,
      state::Song,
      tests::lock,
   },
   suggester::Suggester,
   web::{
      Problem,
      Web,
   },
   *,
};

/// Answers every request with what `respond` returns for `GET /path?query`. The
/// receiver gets the requests together with their content.
pub(super) fn server(respond: fn(&str) -> (u16, Value)) -> (Web, Receiver<String>) {
   let listener = TcpListener::bind("127.0.0.1:0").unwrap();
   let url = format!("http://{}", listener.local_addr().unwrap());
   let (sender, requests) = channel();
   std::thread::spawn(move || {
      for stream in listener.incoming() {
         let mut stream = stream.unwrap();
         let mut reader = BufReader::new(stream.try_clone().unwrap());
         let mut request = String::new();
         reader.read_line(&mut request).unwrap();
         let request = request.trim_end().trim_end_matches(" HTTP/1.1").to_owned();
         let mut length = None;
         loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line.trim().is_empty() {
               break;
            }
            if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
               length = Some(value.trim().parse().unwrap());
            }
         }
         let mut body = vec![0; length.unwrap_or(0)];
         reader.read_exact(&mut body).unwrap();
         let (status, answer) = if length.is_none() && !request.starts_with("GET") {
            (411, Value::Null)
         } else {
            respond(&request)
         };
         // Before the answer, the test may look for it right after that.
         let body = String::from_utf8(body).unwrap();
         let is_over = sender.send(format!("{request} {body}").trim_end().to_owned()).is_err();
         let answer = if answer.is_null() { String::new() } else { answer.to_string() };
         write!(
            stream,
            "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
            answer.len()
         )
         .unwrap();
         if is_over {
            return;
         }
      }
   });
   (Web::with(&url, Login::with_token("abc")), requests)
}

/// A login that nobody has set up.
pub(super) fn nobody() -> Web {
   Web::with("http://127.0.0.1:1", NotSignedIn)
}

struct NotSignedIn;

impl Access for NotSignedIn {
   fn token(&mut self, _time: u64) -> Option<String> {
      None
   }

   fn token_expired(&mut self, _time: u64) {}
}

pub(super) fn track(name: &str) -> Value {
   json!({
      "type": "track",
      "uri": format!("spotify:track:{name}"),
      "name": name,
      "duration_ms": 200_000,
      "artists": [{ "name": "The Paper Lanterns" }],
      "album": { "id": "maps", "name": "Maps of Nowhere", "images": [] },
   })
}

pub(super) fn playlist(id: &str) -> Value {
   json!({ "id": id, "name": id, "owner": { "display_name": "Lukas" }, "images": null })
}

fn not_allowed() -> (u16, Value) {
   (403, json!({ "error": { "status": 403, "message": "Insufficient client scope" } }))
}

pub(super) fn a_list(kind: Kind, id: &str) -> List {
   List {
      kind,
      id: id.to_owned(),
      name: id.to_owned(),
      by: String::new(),
      owner: String::new(),
      cover_url: None,
      count: None,
      version: String::new(),
      about: String::new(),
      is_public: None,
   }
}

#[test]
fn reads_playlists_page_by_page() {
   let (mut web, requests) = server(|request| {
      if request.contains("offset=0") {
         let next = "https://api.spotify.com/next";
         let items = [playlist("one"), Value::Null];
         (200, json!({ "items": items, "next": next, "offset": 0, "limit": 50 }))
      } else {
         (200, json!({ "items": [playlist("two")], "next": null, "offset": 50, "limit": 50 }))
      }
   });
   let names: Vec<_> = web.playlists().unwrap().into_iter().map(|list| list.name).collect();
   assert_eq!(names, ["one", "two"]);
   assert_eq!(requests.recv().unwrap(), "GET /me/playlists?limit=50&offset=0");
   assert_eq!(requests.recv().unwrap(), "GET /me/playlists?limit=50&offset=50");
}

#[test]
fn reads_songs_under_the_old_and_the_new_name() {
   // Songs can be gone, or only be a file on somebody's PC.
   let (mut web, _requests) = server(|request| {
      let mut local = track("mine");
      local["uri"] = json!("spotify:local:mine");
      if request.contains("/items") {
         let items = [json!({ "item": track("new") }), json!({ "item": null }), json!({ "item": local })];
         (200, json!({ "items": items, "next": null }))
      } else {
         (200, json!({ "items": [{ "track": track("old") }], "next": null }))
      }
   });
   let titles = |tracks: Tracks| tracks.items.into_iter().map(|track| track.title).collect::<Vec<_>>();
   assert_eq!(titles(web.tracks(&a_list(Kind::Playlist, "a"), 0).unwrap()), ["new"]);
   assert_eq!(titles(web.tracks(&a_list(Kind::Liked, ""), 0).unwrap()), ["old"]);

   let (mut web, requests) = server(|request| {
      if request.contains("/items") {
         (404, Value::Null)
      } else {
         (200, json!({ "items": [{ "track": track("old") }], "next": null }))
      }
   });
   assert_eq!(titles(web.tracks(&a_list(Kind::Playlist, "a"), 0).unwrap()), ["old"]);
   assert_eq!(requests.recv().unwrap(), "GET /playlists/a/items?limit=50&offset=0");
   assert_eq!(requests.recv().unwrap(), "GET /playlists/a/tracks?limit=50&offset=0");
}

#[test]
fn songs_of_an_album_get_its_name_and_cover() {
   let (mut web, _requests) = server(|_| {
      let song = json!({ "uri": "spotify:track:1", "name": "One", "duration_ms": 1, "artists": [] });
      (200, json!({ "items": [song], "next": null }))
   });
   let album = List {
      cover_url: Some("https://i.scdn.co/1".to_owned()),
      ..a_list(Kind::Album, "maps")
   };
   let tracks = web.tracks(&album, 0).unwrap().items;
   assert_eq!((tracks[0].album.as_str(), &tracks[0].cover_url), ("maps", &album.cover_url));
}

#[test]
fn explains_why_something_does_not_work() {
   let (mut web, _requests) = server(|request| {
      match request {
         request if request.contains("/me/playlists") => not_allowed(),
         request if request.contains("/player/play") => {
            (403, json!({ "error": { "reason": "PREMIUM_REQUIRED" } }))
         },
         request if request.contains("/search") => (429, Value::Null),
         _ => (500, Value::Null),
      }
   });
   let song = Play {
      context: None,
      tracks:  vec!["spotify:track:1".to_owned()],
      length:  0,
      ..Play::default()
   };
   assert_eq!(web.playlists(), Err(Problem::NotAllowed));
   assert_eq!(web.play(&song, None), Err(Problem::PremiumRequired));
   assert_eq!(web.search("a"), Err(Problem::TooManyRequests(Duration::from_mins(1))));
   assert!(matches!(web.devices(), Err(Problem::Failed(_))));
}

/// Waits until the thread is done with what the test asked for.
pub(super) fn until(is_done: impl Fn(&Shelf) -> bool) -> Shelf {
   let start = Instant::now();
   loop {
      if let Some(shelf) = current().filter(|shelf| is_done(shelf)) {
         return shelf;
      }
      assert!(start.elapsed() < Duration::from_secs(10), "too slow: {:?}", current());
      std::thread::sleep(Duration::from_millis(5));
   }
}

pub(super) fn respond(request: &str) -> (u16, Value) {
   match request.split_once('?').map_or(request, |(path, _)| path) {
      "GET /me/playlists" => (200, json!({ "items": [playlist("party")], "next": null })),
      "GET /me/tracks" => (200, json!({ "items": [{ "track": track("liked") }, { "track": track("too") }], "next": null })),
      "GET /playlists/party/items" => {
         (200, json!({ "items": [{ "item": track("a") }, { "item": track("b") }], "next": null }))
      },
      "GET /search" => {
         let tracks = json!({ "items": [track("hit")], "next": null });
         (200, json!({ "tracks": tracks, "playlists": { "items": [null, playlist("mix")] } }))
      },
      "PUT /me/player/play" => (204, Value::Null),
      _ => (404, Value::Null),
   }
}

#[test]
fn browses_searches_and_plays() {
   let _lock = lock();
   stop();
   let (web, requests) = server(respond);
   set_open(true);
   let generation = shared().generation;
   let thread = std::thread::spawn(move || worker::run(generation, web, nobody()));

   let shelf = until(|shelf| shelf.lists.ready().is_some());
   assert_eq!(shelf.page(), Page::Home);
   open_own(0);
   until(|shelf| !shelf.tracks().is_empty());
   let names: Vec<_> = shelf.lists.ready().unwrap().iter().map(|list| &list.name).collect();
   assert_eq!(names, ["Liked Songs", "party"]);
   play(Some(1));

   open_own(1);
   until(|shelf| shelf.tracks().first().is_some_and(|track| track.title == "a"));
   play(Some(1));
   play(None);

   search("  hit");
   let shelf = until(|shelf| shelf.is_searching() && shelf.found.ready().is_some());
   assert_eq!(shelf.found.ready().unwrap().lists[0].name, "mix");
   play(Some(0));
   play_own(1);
   // Nothing there, so nothing happens.
   play_own(9);
   play(Some(7));
   open_found(9);

   let mut played = Vec::new();
   while played.len() < 5 {
      let request = requests.recv_timeout(Duration::from_secs(10)).unwrap();
      if let Some(body) = request.strip_prefix("PUT /me/player/play ") {
         played.push(serde_json::from_str::<Value>(body).unwrap());
      }
   }
   assert_eq!(played, [
      json!({ "uris": ["spotify:track:too"] }),
      json!({ "context_uri": "spotify:playlist:party", "offset": { "uri": "spotify:track:b" } }),
      json!({ "context_uri": "spotify:playlist:party" }),
      json!({ "context_uri": "spotify:album:maps", "offset": { "uri": "spotify:track:hit" } }),
      json!({ "context_uri": "spotify:playlist:party" }),
   ]);

   // Without a search the opened playlist is there again.
   search("");
   assert_eq!(current().unwrap().tracks().len(), 2);
   stop();
   thread.join().unwrap();
   assert!(current().is_none());
}

#[test]
fn shows_public_playlists_if_the_others_are_not_allowed() {
   let _lock = lock();
   stop();
   let (web, _requests) = server(|request| {
      match request.split_once('?').map_or(request, |(path, _)| path) {
         "GET /me" => (200, json!({ "id": "lukas" })),
         "GET /users/lukas/playlists" => (200, json!({ "items": [playlist("party")], "next": null })),
         _ => not_allowed(),
      }
   });
   set_open(true);
   let generation = shared().generation;
   let thread = std::thread::spawn(move || worker::run(generation, web, nobody()));
   let shelf = until(|shelf| shelf.lists.ready().is_some());
   assert!(shelf.notice.is_some());
   open_own(0);
   let failed = |shelf: &Shelf| matches!(shelf.opened, Some((_, Load::Failed(_))));
   let shelf = until(failed);
   assert_eq!(shelf.lists.ready().unwrap().len(), 1);
   stop();
   thread.join().unwrap();
}

#[test]
fn finds_the_playing_song() {
   let track = |title: &str, artist: &str, album: &str| {
      Track {
         uri: format!("spotify:track:{title}-{album}"),
         artist: artist.to_owned(),
         album: album.to_owned(),
         ..Track::for_tests(title)
      }
   };
   let tracks = vec![
      track("Extasy", "One, Two", "Extasy"),
      track("Babylon", "Two", "Three"),
      track("Extasy", "One, Two", "Sampler"),
      track("Extasy", "Somebody", "Trance"),
   ];
   let shelf = Shelf {
      query: "extasy".to_owned(),
      found: Load::Ready(Found {
         tracks,
         ..Found::default()
      }),
      ..Shelf::empty()
   };
   let position = |link: Option<&str>, artist: &str, album: &str| {
      shelf.position_of(&Song {
         title: "Extasy".to_owned(),
         artist: artist.to_owned(),
         album: album.to_owned(),
         link: link.map(str::to_owned),
         ..Song::default()
      })
   };
   assert_eq!(position(Some("spotify:track:Extasy-Trance"), "", ""), Some(3));
   assert_eq!(position(Some("spotify:track:other"), "One, Two", "Sampler"), Some(2));
   // From an album that isn't in the list.
   assert_eq!(position(None, "Two", "Best of"), Some(0));
   assert_eq!(position(None, "Nobody", "Best of"), None);
   assert_eq!(shelf.position_of(&Song::default()), None);
}

#[test]
fn suggests_songs_that_are_not_in_the_playlist() {
   let titles = |web: &mut Web| {
      let mut suggester = Suggester::default();
      let mut next = || suggester.next(web, "spotify:playlist:party").map(|song| song.title);
      let mut titles = [next().unwrap(), next().unwrap()];
      titles.sort();
      assert_eq!(next(), Err(Problem::NotFound), "there are only two");
      titles
   };
   let (mut web, _requests) = server(|request| {
      if request.contains("/recommendations") {
         (200, json!({ "tracks": [track("a"), track("x"), track("y")] }))
      } else {
         respond(request)
      }
   });
   assert_eq!(titles(&mut web), ["x", "y"]);

   // Without recommendations it's more from the same artist.
   let (mut web, _requests) = server(|request| {
      if request.contains("/search") {
         assert!(request.contains("artist%3A"), "{request}");
         let mut other = track("z");
         other["artists"] = json!([{ "name": "Somebody" }]);
         let tracks = [track("b"), track("x"), track("y"), other];
         (200, json!({ "tracks": { "items": tracks, "next": null } }))
      } else {
         respond(request)
      }
   });
   assert_eq!(titles(&mut web), ["x", "y"]);
}

#[test]
fn puts_a_song_into_the_queue() {
   let (mut web, requests) = server(|_| (204, Value::Null));
   assert_eq!(web.queue(&Track::for_tests("a")), Ok(()));
   assert_eq!(requests.recv().unwrap(), "POST /me/player/queue?uri=spotify%3Atrack%3Aa");
}

#[test]
fn knows_the_artist_of_songs_that_were_loaded() {
   let track = Track {
      artist: "Dido".to_owned(),
      ..Track::for_tests("White Flag")
   };
   let song = Song {
      title: track.title.clone(),
      link: Some(track.uri.clone()),
      ..Song::default()
   };
   let mut shelf = Shelf::empty();
   assert_eq!(shelf.artist_of(&song), None);
   shelf.queue = Load::Ready(queue::Queue {
      recent: vec![track],
      ..queue::Queue::default()
   });
   assert_eq!(shelf.artist_of(&song).as_deref(), Some("Dido"));
   assert_eq!(shelf.artist_of(&Song::default()), None);
}
