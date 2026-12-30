//! Runs against a tiny web server instead of Spotify.

use std::{
   io::{
      BufRead as _,
      BufReader,
      Write as _,
   },
   net::TcpListener,
   thread::JoinHandle,
};

use super::{
   super::playback::tests::answer,
   *,
};

const T: u64 = 1_800_000_000_000;

/// Gives these answers one after the other. Joining the thread returns the
/// requests as `GET /path token`.
fn server(answers: Vec<(&'static str, String)>) -> (Connect, JoinHandle<Vec<String>>) {
   let listener = TcpListener::bind("127.0.0.1:0").unwrap();
   let url = format!("http://{}/player", listener.local_addr().unwrap());
   let thread = std::thread::spawn(move || {
      let respond = |(head, body): (&str, String)| {
         let (mut stream, _) = listener.accept().unwrap();
         let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
         let request = lines.next().unwrap().unwrap();
         let mut token = String::new();
         for line in lines.map(Result::unwrap).take_while(|line| !line.is_empty()) {
            if let Some(value) = line.strip_prefix("Authorization: Bearer ") {
               token = value.to_owned();
            }
         }
         let length = body.len();
         write!(
            stream,
            "HTTP/1.1 {head}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
         )
         .unwrap();
         format!("{} {token}", request.trim_end_matches(" HTTP/1.1"))
      };
      answers.into_iter().map(respond).collect()
   });
   (Connect::with(&url, Login::with_token("abc")), thread)
}

fn ok() -> (&'static str, String) {
   ("200 OK", answer().to_string())
}

fn empty(head: &'static str) -> (&'static str, String) {
   (head, String::new())
}

#[test]
fn asks_only_every_few_seconds() {
   let (mut connect, requests) = server(vec![ok(), empty("204 No Content")]);
   let song = connect.poll(T).expect("a song").song;
   assert_eq!((song.title.as_str(), song.is_playing), ("Late Train Home", true));
   // From memory, the server would hang on a third request.
   assert!(connect.poll(T + 4_000).is_some());
   assert!(connect.poll(T + 5_000).is_none());
   assert!(connect.poll(T + 20_000).is_none());
   assert_eq!(requests.join().unwrap(), [
      "GET /player?additional_types=track%2Cepisode abc",
      "GET /player?additional_types=track%2Cepisode abc"
   ]);
}

#[test]
fn clicks_go_to_the_other_device() {
   let accepted = || empty("204 No Content");
   let (mut connect, requests) =
      server(vec![ok(), accepted(), accepted(), accepted(), accepted(), accepted(), ok()]);
   connect.poll(T);
   connect.run(Command::Toggle, T);
   assert!(!connect.poll(T).unwrap().song.is_playing, "shows it right away");
   connect.run(Command::Toggle, T);
   connect.run(Command::Next, T);
   connect.run(Command::Repeat(Repeat::One), T);
   connect.run(Command::Seek(10_000), T);
   assert_eq!(connect.poll(T).unwrap().song.repeat, Some(Repeat::One));
   assert!(connect.poll(T + 1_000).is_some());
   assert_eq!(requests.join().unwrap()[1..6], [
      "PUT /player/pause abc",
      "PUT /player/play abc",
      "POST /player/next abc",
      "PUT /player/repeat?state=track abc",
      "PUT /player/seek?position_ms=10000 abc"
   ]);
}

#[test]
fn asks_again_when_discord_says_so() {
   let (mut connect, requests) = server(vec![empty("204 No Content"), ok(), ok()]);
   assert!(connect.poll(T).is_none());
   connect.poll_now(T + 2_000);
   assert!(connect.poll(T + 2_000).is_some());
   assert!(connect.poll(T + 3_000).is_some());
   assert_eq!(requests.join().unwrap().len(), 3);
}

#[test]
fn a_refused_click_changes_nothing() {
   let refused = r#"{"error":{"status":403,"reason":"PREMIUM_REQUIRED"}}"#;
   let (mut connect, requests) = server(vec![ok(), ("403 Forbidden", refused.to_owned())]);
   connect.poll(T);
   connect.run(Command::Toggle, T);
   assert!(connect.poll(T).unwrap().song.is_playing);
   requests.join().unwrap();
}

#[test]
fn changes_the_volume() {
   let (mut connect, requests) = server(vec![ok(), empty("204 No Content")]);
   connect.poll(T);
   connect.run(Command::Volume(40), T);
   assert_eq!(connect.poll(T).unwrap().song.volume, Some(40));
   assert_eq!(requests.join().unwrap()[1], "PUT /player/volume?volume_percent=40 abc");
}

#[test]
fn no_slider_without_premium() {
   let refused = r#"{"error":{"status":403,"reason":"PREMIUM_REQUIRED"}}"#;
   let (mut connect, requests) = server(vec![ok(), ("403 Forbidden", refused.to_owned()), ok()]);
   connect.poll(T);
   connect.run(Command::Volume(40), T);
   assert_eq!(connect.poll(T).unwrap().song.volume, None);
   assert_eq!(connect.poll(T + 1_000).unwrap().song.volume, None);
   requests.join().unwrap();
}

#[test]
fn only_uses_the_volume_of_this_pc() {
   let (mut connect, requests) = server(vec![ok()]);
   let local = |title: &str| {
      Song {
         title: title.to_owned(),
         ..Song::default()
      }
   };
   assert_eq!(connect.volume_here(&local("Late Train Home")), None, "not asked yet");
   connect.poll(T);
   assert_eq!(connect.volume_here(&local("Late Train Home")), Some(65));
   assert_eq!(connect.link_here(&local("Late Train Home")).as_deref(), Some("spotify:track:1"));
   assert_eq!(connect.link_here(&local("Other")), None);
   // Something else plays on the phone.
   assert_eq!(connect.volume_here(&local("Other")), None);
   connect.current.as_mut().unwrap().is_this_pc = true;
   assert_eq!(connect.volume_here(&local("Other")), Some(65));
   requests.join().unwrap();
}

#[test]
fn our_own_player_is_this_pc() {
   assert!(is_this_pc(DEVICE_NAME));
   assert!(!is_this_pc("iPhone"));
}

#[test]
fn an_old_token_is_thrown_away() {
   let (mut connect, requests) = server(vec![empty("401 Unauthorized")]);
   assert!(connect.poll(T).is_none());
   assert_eq!(connect.login.token(T), None);
   requests.join().unwrap();
}

#[test]
fn waits_as_long_as_spotify_says() {
   let (mut connect, requests) = server(vec![
      ok(),
      empty("429 Too Many Requests\r\nRetry-After: 120"),
   ]);
   connect.poll(T);
   assert!(connect.poll(T + 5_000).is_some());
   assert!(connect.poll(T + 124_000).is_some(), "still the old answer");
   connect.poll_now(T + 124_000);
   assert_eq!(connect.next_poll, T + 125_000);
   requests.join().unwrap();
}

#[test]
fn gives_up_after_a_few_failures() {
   let error = || empty("502 Bad Gateway");
   let (mut connect, requests) = server(vec![ok(), error(), error(), error()]);
   connect.poll(T);
   assert!(connect.poll(T + 5_000).is_some());
   assert!(connect.poll(T + 10_000).is_some());
   assert!(connect.poll(T + 20_000).is_none());
   assert_eq!(connect.next_poll, T + 35_000);
   requests.join().unwrap();
}

#[test]
fn is_there_when_the_next_song_starts() {
   let mut song = parse(&answer(), T).unwrap().song;
   assert_eq!(pause_after(&song), WHILE_PLAYING_MS);
   song.position.as_mut().unwrap().ms = 220_000;
   assert_eq!(pause_after(&song), 2_500);
   song.is_playing = false;
   assert_eq!(pause_after(&song), WHILE_PAUSED_MS);
}
