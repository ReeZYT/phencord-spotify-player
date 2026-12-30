//! Runs against a made up Soloist on this PC.

use std::{
   net::TcpListener,
   thread::JoinHandle,
};

use serde_json::{
   Value,
   json,
};
use tungstenite::Message;

use super::{
   super::state::{
      Position,
      Repeat,
   },
   memory::Memory,
   messages::messages_for,
   session::{
      Session,
      connect,
   },
   *,
};

const T: u64 = 1_800_000_000_000;
const PLAYLIST: &str = "spotify:playlist:1";

fn entity(name: &str) -> Value {
   json!({ "decorations": { "identity": { "name": name } } })
}

fn state(status: &str, is_active: bool) -> Value {
   let mut item = entity("Late Train Home");
   item["decorations"]["creators"] = json!([entity("The Paper Lanterns"), entity("Somebody")]);
   item["decorations"]["parent"] = json!({ "entity": entity("Maps of Nowhere") });
   item["decorations"]["playback"] = json!({ "duration_ms": 222_000 });
   item["decorations"]["visual_identity"] = json!({ "cover": [
      { "size": "small", "url": "https://i.scdn.co/small" },
      { "size": "default", "url": "https://i.scdn.co/default" },
   ] });
   json!({
      "type": "playback_state",
      "status": status,
      "is_active": is_active,
      "item": item,
      "context": { "uri": PLAYLIST },
      "position": { "position_ms": 86_000, "timestamp_ms": T - 50, "speed": 1.0 },
      "volume": 65,
      "options": { "shuffle": true, "repeat": "context" },
      "available_actions": { "pause": {}, "seek": {}, "shuffle": {}, "set_repeat": {} },
   })
}

fn nothing() -> Value {
   json!({ "type": "playback_state", "status": "idle", "is_active": true, "item": null })
}

fn login() -> Value {
   json!({ "type": "auth_state", "logged_in": true, "is_active": false })
}

/// Sends `greeting`, then the next of `answers` after every message. Joining the
/// thread returns the messages it got.
fn soloist(
   greeting: Vec<Value>,
   answers: Vec<Value>,
) -> (Session<std::net::TcpStream>, JoinHandle<Vec<Value>>) {
   let listener = TcpListener::bind("127.0.0.1:0").unwrap();
   let port = listener.local_addr().unwrap().port();
   let thread = std::thread::spawn(move || {
      let mut socket = tungstenite::accept(listener.accept().unwrap().0).unwrap();
      for event in greeting {
         socket.send(Message::text(event.to_string())).unwrap();
      }
      let mut answers = answers.into_iter();
      let mut got = Vec::new();
      while let Ok(Message::Text(text)) = socket.read() {
         got.push(serde_json::from_str(&text).unwrap());
         if let Some(answer) = answers.next() {
            socket.send(Message::text(answer.to_string())).unwrap();
         }
      }
      got
   });
   (connect(port).unwrap(), thread)
}

fn no_memory() -> Memory {
   Memory::load(std::path::Path::new("/does/not/exist"))
}

fn names(messages: &[Value]) -> Vec<&str> {
   messages.iter().map(|m| m["command"].as_str().unwrap()).collect()
}

#[test]
fn reads_the_state() {
   let live = Live::parse(&state("playing", true), T);
   let song = live.song.clone().unwrap();
   assert_eq!(song.title, "Late Train Home");
   assert_eq!(song.artist, "The Paper Lanterns, Somebody");
   assert_eq!(song.album, "Maps of Nowhere");
   assert_eq!((song.duration_ms, song.volume), (222_000, Some(65)));
   assert_eq!(song.position, Some(Position { ms: 86_000, at: T - 50 }));
   assert_eq!((song.shuffle, song.repeat), (Some(true), Some(Repeat::All)));
   assert!(song.is_playing && song.can_seek && song.can_control);
   assert_eq!(live.cover_url.as_deref(), Some("https://i.scdn.co/default"));
   assert_eq!(live.context.as_deref(), Some(PLAYLIST));
   assert!(live.is_active);

   // Soloist's clock is completely off.
   let late = Live::parse(&state("playing", true), T + 60_000);
   assert_eq!(late.song.unwrap().position.unwrap().at, T + 60_000);
   assert_eq!(Live::parse(&nothing(), T).song, None);
   assert_eq!(Live::parse(&json!({}), T), Live::NOTHING);
}

#[test]
fn hides_what_is_not_possible() {
   let mut state = state("paused", true);
   state["available_actions"] = json!({ "play": {} });
   let song = Live::parse(&state, T).song.unwrap();
   assert_eq!((song.shuffle, song.repeat), (None, None));
   assert!(!song.can_seek && !song.is_playing);
}

#[test]
fn repeat_needs_two_messages_in_the_right_order() {
   let sent = |repeat| {
      let messages = messages_for(Command::Repeat(repeat), true);
      let part = |m: &Value| (m["command"].as_str().unwrap().to_owned(), m["enabled"] == true);
      messages.iter().map(part).collect::<Vec<_>>()
   };
   let context = |on| ("set_repeat_context".to_owned(), on);
   let track = |on| ("set_repeat_track".to_owned(), on);
   assert_eq!(sent(Repeat::Off), [track(false), context(false)]);
   assert_eq!(sent(Repeat::All), [track(false), context(true)]);
   assert_eq!(sent(Repeat::One), [context(false), track(true)]);
}

#[test]
fn knows_whether_it_was_paired() {
   let logged_out = json!({ "type": "auth_state", "logged_in": false, "is_active": false });
   let (mut session, thread) = soloist(vec![logged_out, login()], vec![state("paused", true)]);
   session.read(|| T).unwrap();
   assert_eq!(session.status(), Status::NotPaired);
   session.read(|| T).unwrap();
   assert_eq!(session.status(), Status::Ready);
   session.read(|| T).unwrap();
   assert!(session.live.is_active && !session.live.is_playing());
   drop(session);
   assert_eq!(names(&thread.join().unwrap()), ["get_state", "get_queue"]);
}

#[test]
fn keeps_the_queue_while_the_song_changes() {
   let entry = |name: &str, source: &str| {
      let mut item = entity(name);
      item["uri"] = json!(format!("spotify:track:{name}"));
      json!({ "uid": name, "source": source, "item": item })
   };
   let queue = json!({
      "type": "queue_changed",
      "previous": [entry("Before", "context")],
      "upcoming": [entry("Next", "queue"), entry("Later", "autoplay"), { "item": null }],
   });
   let mut playing = state("playing", true);
   playing["audio_quality"] = json!({ "tier": "VERY_HIGH", "source_bit_depth": 24 });
   let (mut session, thread) = soloist(vec![queue, playing], vec![]);
   session.read(|| T).unwrap();
   session.read(|| T).unwrap();
   let Queue { upcoming, previous } = &session.live.queue;
   let upcoming: Vec<_> = upcoming.iter().map(|next| (&*next.song.title, &*next.source)).collect();
   assert_eq!(upcoming, [("Next", "queue"), ("Later", "autoplay")]);
   assert_eq!(previous[0].song.link.as_deref(), Some("spotify:track:Before"));
   let quality = session.live.song.as_ref().unwrap().quality.as_deref();
   assert_eq!(quality, Some("Very high, 24 bit"));
   session.run(Order::Queue("spotify:track:Next".to_owned()), T).unwrap();
   drop(session);
   assert_eq!(names(&thread.join().unwrap()), ["add_to_queue"]);
}

#[test]
fn clicks_go_to_soloist() {
   let (mut session, thread) = soloist(vec![state("playing", true)], vec![]);
   session.read(|| T).unwrap();
   // Nothing new is not an error.
   session.read(|| T).unwrap();
   for command in [
      Command::Toggle,
      Command::Toggle,
      Command::Next,
      Command::Previous,
      Command::Seek(5),
      Command::Volume(30),
      Command::Shuffle(false),
   ] {
      session.run(Order::Command(command), T).unwrap();
   }
   drop(session);
   let got = thread.join().unwrap();
   assert_eq!(names(&got), [
      "pause",
      "play",
      "skip_next",
      "skip_prev",
      "seek",
      "set_volume",
      "set_shuffle"
   ]);
   assert_eq!((&got[4]["position_ms"], &got[5]["volume"]), (&json!(5), &json!(30)));
}

#[test]
fn takes_over_from_the_phone() {
   let answers = vec![state("paused", true), state("playing", true)];
   let (mut session, thread) = soloist(vec![state("paused", false)], answers);
   let memory = no_memory();
   session.read(|| T).unwrap();
   session.run(Order::PlayHere, T).unwrap();
   session.go_on(&memory, T).unwrap();
   session.read(|| T).unwrap();
   session.go_on(&memory, T).unwrap();
   session.read(|| T).unwrap();
   for later in [100, 60_000] {
      session.go_on(&memory, T + later).unwrap();
   }
   assert!(session.live.is_playing());
   drop(session);
   assert_eq!(names(&thread.join().unwrap()), ["activate", "play"]);
}

#[test]
fn starts_the_last_playlist_if_spotify_forgot_it() {
   let (mut session, thread) = soloist(vec![nothing()], vec![nothing(), nothing()]);
   let mut memory = no_memory();
   memory.update(&Live::parse(&state("playing", true), T));
   session.read(|| T).unwrap();
   session.run(Order::Command(Command::Toggle), T).unwrap();
   session.go_on(&memory, T).unwrap();
   session.go_on(&memory, T + 1_000).unwrap();
   session.go_on(&memory, T + 3_000).unwrap();
   session.go_on(&memory, T + 9_000).unwrap();
   for _ in 0..2 {
      session.read(|| T).unwrap();
   }
   drop(session);
   let got = thread.join().unwrap();
   assert_eq!(names(&got), ["activate", "play", "play"]);
   assert_eq!((&got[1]["uri"], &got[2]["uri"]), (&Value::Null, &json!(PLAYLIST)));
}

#[test]
fn remembers_the_last_playlist_and_volume() {
   let dir = std::env::temp_dir().join(format!("phencord-memory-{}", std::process::id()));
   let mut memory = Memory::load(&dir);
   assert_eq!((memory.context.as_deref(), memory.volume), (None, 40));
   memory.update(&Live::parse(&state("playing", true), T));
   memory.save(T);
   // Nothing plays anymore, that doesn't make it forget.
   memory.update(&Live::NOTHING);
   memory.save(T + 10_000);
   let memory = Memory::load(&dir);
   assert_eq!((memory.context.as_deref(), memory.volume), (Some(PLAYLIST), 65));
   let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn says_what_is_missing() {
   let _lock = super::super::tests::lock();
   configure(None, Sound::default());
   assert!(idle_song().is_none());

   configure(Some("  "), Sound::default());
   let song = idle_song().unwrap();
   assert!(song.is_idle && !song.can_control);
   assert_eq!(song.artist, "Add your key in the settings");
   assert_eq!(page(), Some(KEY_PAGE));

   configure(Some("my key"), Sound::default());
   assert_eq!(idle_song().unwrap().artist, "The key in the settings looks wrong");
   configure(Some("spak_half"), Sound::default());
   assert_eq!(idle_song().unwrap().artist, "The key in the settings looks wrong");
   assert!(!is_ready() && playing_here().is_none());
   configure(None, Sound::default());
   assert_eq!(page(), None);
}

#[test]
fn only_podcasts_have_a_show_instead_of_an_artist() {
   let by = |link: &str| {
      let mut state = state("playing", true);
      state["item"]["uri"] = json!(link);
      state["item"]["decorations"]["creators"] = Value::Null;
      let song = Live::parse(&state, T).song.unwrap();
      (song.artist, song.album)
   };
   // Soloist leaves out the artist sometimes, the album is not one.
   assert_eq!(by("spotify:track:1"), (String::new(), "Maps of Nowhere".to_owned()));
   assert_eq!(by("spotify:episode:1"), ("Maps of Nowhere".to_owned(), String::new()));
}
