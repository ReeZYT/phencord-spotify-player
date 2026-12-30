//! The browser and Spotify are played by the tests.

use std::{
   io::{
      Read as _,
      Write as _,
   },
   net::{
      TcpListener,
      TcpStream,
   },
};

use super::{
   sign_in::{
      Attempt,
      Request,
      wait_for_code,
   },
   *,
};

/// Sends one request and returns the whole answer.
fn visit(port: u16, path: &str) -> String {
   let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
   write!(stream, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").unwrap();
   let mut answer = String::new();
   stream.read_to_string(&mut answer).unwrap();
   answer
}

/// Answers one request like Spotify's token page.
fn spotify_says(status: u16, answer: &'static str) -> String {
   let listener = TcpListener::bind("127.0.0.1:0").unwrap();
   let url = format!("http://{}", listener.local_addr().unwrap());
   std::thread::spawn(move || {
      let (mut stream, _) = listener.accept().unwrap();
      // The question can arrive in several parts.
      stream.set_read_timeout(Some(std::time::Duration::from_millis(200))).unwrap();
      let mut request = [0; 4096];
      while stream.read(&mut request).is_ok_and(|length| length > 0) {}
      let length = answer.len();
      write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{answer}")
         .unwrap();
   });
   url
}

#[test]
fn asks_spotify_for_the_permission() {
   let attempt = Attempt::new("my-id", 43_821).unwrap();
   assert!(attempt.verifier.len() >= 43 && attempt.verifier != attempt.state);
   let question = attempt.question().unwrap();
   assert!(question.starts_with("https://accounts.spotify.com/authorize?response_type=code&client_id=my-id&"));
   assert!(question.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A43821%2Fcallback"));
   assert!(question.contains("playlist-modify-private") && !question.contains(&attempt.verifier));
}

#[test]
fn only_takes_the_answer_to_its_own_question() {
   let attempt = Attempt {
      state: "right".to_owned(),
      ..Attempt::new("my-id", 1).unwrap()
   };
   let understand = |path: &str| attempt.understand(&format!("GET {path} HTTP/1.1"));
   assert_eq!(understand("/"), Request::Start);
   assert_eq!(understand("/callback?code=a%2Fb&state=right"), Request::Done("a/b".to_owned()));
   assert_eq!(understand("/callback?error=access_denied&state=right"), Request::Refused("access_denied".to_owned()));
   for other in ["/callback?code=a&state=wrong", "/callback?code=a", "/favicon.ico"] {
      assert_eq!(understand(other), Request::Other, "{other}");
   }
   assert_eq!(attempt.understand("POST /callback?code=a&state=right HTTP/1.1"), Request::Other);
}

#[test]
fn waits_until_the_browser_comes_back() {
   let listener = TcpListener::bind("127.0.0.1:0").unwrap();
   let port = listener.local_addr().unwrap().port();
   let attempt = Attempt::new("my-id", port).unwrap();
   let back = format!("/callback?code=secret&state={}", attempt.state);
   let browser = std::thread::spawn(move || {
      let start = visit(port, "/");
      assert!(start.starts_with("HTTP/1.1 302") && start.contains("Location: https://accounts.spotify.com/"));
      assert!(visit(port, "/favicon.ico").starts_with("HTTP/1.1 404"));
      assert!(visit(port, &back).contains("go back to Discord"));
   });
   assert_eq!(wait_for_code(&listener, &attempt, || true).unwrap(), "secret");
   browser.join().unwrap();
   assert!(wait_for_code(&listener, &attempt, || false).is_err());
}

#[test]
fn reads_tokens() {
   let url = spotify_says(200, r#"{"access_token":"a","refresh_token":"r","expires_in":3600}"#);
   let tokens = spotify::trade(&agent(), &url, "id", "code", "redirect", "verifier").ok().unwrap();
   assert_eq!((tokens.access.as_str(), tokens.refresh.as_str()), ("a", "r"));
   assert!(tokens.valid_until > now_ms() + 3_000_000);

   // The old one stays valid if there is no new one.
   let url = spotify_says(200, r#"{"access_token":"b","expires_in":3600}"#);
   assert_eq!(spotify::renew(&agent(), &url, "id", "old").ok().unwrap().refresh, "old");

   let url = spotify_says(400, r#"{"error":"invalid_grant"}"#);
   assert_eq!(spotify::renew(&agent(), &url, "id", "old").err(), Some(Refused::SignInAgain));
   let url = spotify_says(400, r#"{"error":"invalid_client"}"#);
   assert!(matches!(spotify::renew(&agent(), &url, "id", "old"), Err(Refused::Other(_))));
}

#[test]
fn stays_signed_in_after_a_restart() {
   // Made by an older version that asked for less, it still works.
   let file = to_file("my-id", &Tokens::to_renew("r"), "user-library-read");
   let (tokens, scopes) = from_file(&file, "my-id").unwrap();
   assert_eq!((tokens.refresh.as_str(), scopes.as_str()), ("r", "user-library-read"));
   assert!(from_file(&file, "other-id").is_none());
}
