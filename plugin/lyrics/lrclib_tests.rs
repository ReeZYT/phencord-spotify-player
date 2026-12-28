//! Runs against a tiny web server instead of LRCLIB.

use std::{
   io::{
      BufRead as _,
      BufReader,
      Write as _,
   },
   net::TcpListener,
};

use serde_json::json;

use super::{
   super::tests::text,
   *,
};

/// Gives these answers one after the other, returns the result and the paths
/// that were asked for.
fn find_with(answers: Vec<(&'static str, Value)>, title: &str) -> (Answer, Vec<String>) {
   let listener = TcpListener::bind("127.0.0.1:0").unwrap();
   let api = format!("http://{}", listener.local_addr().unwrap());
   let server = std::thread::spawn(move || {
      let respond = |(head, body): (&str, Value)| {
         let (mut stream, _) = listener.accept().unwrap();
         let mut lines = BufReader::new(stream.try_clone().unwrap())
            .lines()
            .map(Result::unwrap);
         let request = lines.next().unwrap();
         lines.take_while(|line| !line.is_empty()).for_each(drop);
         let body = body.to_string();
         let length = body.len();
         write!(
            stream,
            "HTTP/1.1 {head}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
         )
         .unwrap();
         request.trim_end_matches(" HTTP/1.1").to_owned()
      };
      answers.into_iter().map(respond).collect()
   });
   let track = Track {
      title:   title.to_owned(),
      artist:  "Tim, Tom".to_owned(),
      album:   "Album (Deluxe Edition)".to_owned(),
      seconds: 200,
   };
   (find_at(&api, &track), server.join().unwrap())
}

/// `id` is also the first line, the other lines are the same everywhere.
fn entry(id: u64, title: &str, duration: f64) -> Value {
   json!({
      "id": id,
      "trackName": title,
      "duration": duration,
      "instrumental": false,
      "syncedLyrics": format!("[00:01.00]{id}\n[00:02.00]One\n[00:03.00]Two\n[00:04.00]Three"),
   })
}

/// Has a time for every word, not only for the lines.
fn entry_with_words(id: u64, title: &str, duration: f64) -> Value {
   let line = |second, text: &str| {
      let at = second * 1_000;
      json!({ "start_ms": at, "words": [{ "start_ms": at, "text": text }] })
   };
   let lines = [
      line(1, &id.to_string()),
      line(2, "One"),
      line(3, "Two"),
      line(4, "Three"),
   ];
   let mut entry = entry(id, title, duration);
   entry["hasWordSync"] = json!(true);
   // JSON is valid YAML too.
   entry["lyricsfile"] = json!(json!({ "lines": lines }).to_string());
   entry
}

fn ok(body: Value) -> (&'static str, Value) {
   ("200 OK", body)
}

fn not_found() -> (&'static str, Value) {
   ("404 Not Found", json!({}))
}

fn unavailable() -> (&'static str, Value) {
   ("503 Service Unavailable", json!({}))
}

/// The entry that was taken.
fn id(answer: Answer) -> String {
   text(answer.unwrap().expect("lyrics").current(1_000))
}

#[test]
fn asks_for_the_song_and_for_similar_ones() {
   let answers = vec![ok(entry(1, "Song", 200.0)), ok(json!([])), ok(json!([]))];
   let (answer, requests) = find_with(answers, "Song - Remastered 2011");
   assert_eq!(id(answer), "1");
   assert_eq!(requests, [
      "GET /get?track_name=Song+-+Remastered+2011&artist_name=Tim%2C+Tom&duration=200",
      "GET /search?track_name=Song&artist_name=Tim",
      "GET /search?track_name=Song&artist_name=Tim&album_name=Album"
   ]);
}

#[test]
fn prefers_times_for_every_word() {
   let similar = json!([entry(2, "Song", 200.0), entry_with_words(3, "Song", 204.0)]);
   let answers = vec![
      ok(entry(1, "Song", 200.0)),
      ok(similar.clone()),
      ok(similar),
   ];
   assert_eq!(id(find_with(answers, "Song").0), "3");
}

#[test]
fn other_recordings_do_not_count() {
   let similar = json!([
      entry(1, "Song", 260.0),
      entry(2, "Song (Live)", 200.0),
      { "id": 3, "trackName": "Song", "duration": 200.0, "syncedLyrics": null },
   ]);
   let answers = vec![not_found(), ok(similar), ok(json!([]))];
   assert_eq!(find_with(answers, "Song").0, Ok(None));

   let instrumental = json!({ "instrumental": true, "syncedLyrics": null });
   assert_eq!(find_with(vec![ok(instrumental)], "Song").0, Ok(None));
}

#[test]
fn problems_are_not_the_same_as_no_lyrics() {
   let (answer, _) = find_with(vec![unavailable()], "Song");
   assert_eq!(answer.unwrap_err().retry_ms, RETRY_MS);
   let (answer, _) = find_with(vec![not_found(), ok(json!([])), unavailable()], "Song");
   assert!(answer.is_err());

   // One answer is enough.
   let answers = vec![ok(entry(1, "Song", 200.0)), unavailable(), unavailable()];
   assert_eq!(id(find_with(answers, "Song").0), "1");
}

#[test]
fn removes_additions_from_titles() {
   assert_eq!(plain_title("Song (feat. Somebody) [Radio Edit]"), "Song");
   assert_eq!(plain_title("Song - Remastered 2011"), "Song");
   assert_eq!(plain_title("Song - Live Version"), "Song - Live Version");
   assert_eq!(plain_title("Anti-Hero"), "Anti-Hero");
   assert_eq!(
      plain_title("(I Can't Get No) Satisfaction"),
      "(I Can't Get No) Satisfaction"
   );
}
