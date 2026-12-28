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
      seconds: 200,
   };
   (find_at(&api, &track), server.join().unwrap())
}

fn entry(duration: f64, words: &str) -> Value {
   json!({
      "duration": duration,
      "instrumental": false,
      "plainLyrics": words,
      "syncedLyrics": format!("[00:01.00] {words}"),
   })
}

fn first_line(answer: Answer) -> String {
   text(answer.unwrap().expect("lyrics").at(1_000).0)
}

#[test]
fn takes_the_exact_song() {
   let (answer, requests) = find_with(vec![("200 OK", entry(200.0, "Hello"))], "Song");
   assert_eq!(first_line(answer), "Hello");
   assert_eq!(requests, [
      "GET /get?track_name=Song&artist_name=Tim%2C+Tom&duration=200"
   ]);
}

#[test]
fn searches_for_a_similar_name() {
   let entries = json!([
      entry(260.0, "live version"),
      entry(201.5, "close"),
      entry(200.4, "closest"),
      { "duration": 200.0, "syncedLyrics": null },
   ]);
   let answers = vec![("404 Not Found", json!({})), ("200 OK", entries)];
   let (answer, requests) = find_with(answers, "Song - Remastered 2011");
   assert_eq!(first_line(answer), "closest");
   assert_eq!(requests[1], "GET /search?track_name=Song&artist_name=Tim");
}

#[test]
fn other_versions_do_not_count() {
   let entries = json!([entry(260.0, "live version")]);
   let answers = vec![("404 Not Found", json!({})), ("200 OK", entries)];
   assert_eq!(find_with(answers, "Song").0, Ok(None));

   let instrumental = json!({ "instrumental": true, "syncedLyrics": null });
   assert_eq!(
      find_with(vec![("200 OK", instrumental)], "Song").0,
      Ok(None)
   );
}

#[test]
fn problems_are_not_the_same_as_no_lyrics() {
   let (answer, _) = find_with(vec![("503 Service Unavailable", json!({}))], "Song");
   assert_eq!(answer.unwrap_err().retry_ms, RETRY_MS);
}

#[test]
fn removes_additions_from_titles() {
   assert_eq!(plain_title("Song (feat. Somebody) - Live"), "Song");
   assert_eq!(plain_title("Anti-Hero"), "Anti-Hero");
   assert_eq!(
      plain_title("(I Can't Get No) Satisfaction"),
      "(I Can't Get No) Satisfaction"
   );
}
