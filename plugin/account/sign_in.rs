//! Asks for the permission in the browser. Spotify sends the browser back to a
//! tiny web server on this PC, which only runs until then.

use std::{
   io::{
      BufRead as _,
      BufReader,
      ErrorKind,
      Read as _,
      Write as _,
   },
   net::{
      TcpListener,
      TcpStream,
   },
   time::{
      Duration,
      Instant,
   },
};

use anyhow::{
   Context as _,
   Result,
   anyhow,
   bail,
};
use base64::{
   Engine as _,
   engine::general_purpose::URL_SAFE_NO_PAD,
};
use sha2::{
   Digest as _,
   Sha256,
};

use super::{
   super::{
      language::say,
      source::{
         agent,
         open,
      },
   },
   spotify::{
      self,
      Tokens,
   },
};

/// The README tells everyone to enter this address at Spotify.
const PORT: u16 = 43_821;
const AUTHORIZE: &str = "https://accounts.spotify.com/authorize";
/// See and change playlists and the songs with a heart, and see what you listen to
/// the most.
pub(super) const SCOPES: &str = "playlist-read-private playlist-read-collaborative \
                                 playlist-modify-public playlist-modify-private user-library-read \
                                 user-library-modify user-follow-read user-follow-modify \
                                 user-read-playback-state user-read-recently-played \
                                 user-top-read user-read-playback-position \
                                 ugc-image-upload";
const PATIENCE: Duration = Duration::from_mins(5);
const MAX_REQUEST_BYTES: u64 = 16 * 1024;

/// What belongs to one login, so that nobody else can finish it.
pub(super) struct Attempt {
   pub(super) client_id: String,
   pub(super) redirect:  String,
   pub(super) state:     String,
   pub(super) verifier:  String,
}

/// What the browser wanted from our server.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Request {
   /// The first page, it only leads to Spotify.
   Start,
   /// Back from Spotify, with a code.
   Done(String),
   /// Back from Spotify, but without permission.
   Refused(String),
   /// The icon of the page, or somebody else.
   Other,
}

impl Attempt {
   pub(super) fn new(client_id: &str, port: u16) -> Result<Self> {
      Ok(Self {
         client_id: client_id.to_owned(),
         redirect:  format!("http://127.0.0.1:{port}/callback"),
         state:     random()?,
         verifier:  random()?,
      })
   }

   /// Spotify's page with the question.
   pub(super) fn question(&self) -> Result<String> {
      let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(self.verifier.as_bytes()));
      let url = url::Url::parse_with_params(AUTHORIZE, [
         ("response_type", "code"),
         ("client_id", &self.client_id),
         ("scope", SCOPES),
         ("redirect_uri", &self.redirect),
         ("state", &self.state),
         ("code_challenge_method", "S256"),
         ("code_challenge", &challenge),
      ])?;
      Ok(url.into())
   }

   /// `line` is the first one of the request, like `GET /callback?code=... HTTP/1.1`.
   pub(super) fn understand(&self, line: &str) -> Request {
      let path = line.strip_prefix("GET ").and_then(|line| line.split(' ').next());
      let url = path.and_then(|path| url::Url::parse(&format!("http://127.0.0.1{path}")).ok());
      let Some(url) = url else {
         return Request::Other;
      };
      let value = |name: &str| {
         let mut pairs = url.query_pairs();
         pairs.find(|(key, _)| key == name).map(|(_, value)| value.into_owned())
      };
      match url.path() {
         "/" => Request::Start,
         "/callback" if value("state").as_ref() == Some(&self.state) => {
            match value("code") {
               Some(code) => Request::Done(code),
               None => Request::Refused(value("error").unwrap_or_default()),
            }
         },
         _ => Request::Other,
      }
   }
}

/// 43 characters, that's the least that Spotify wants.
fn random() -> Result<String> {
   let mut bytes = [0; 32];
   getrandom::getrandom(&mut bytes).map_err(|e| anyhow!("no random numbers: {e}"))?;
   Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// Blocks until the user has answered. `is_wanted` turns `false` if this login
/// doesn't matter anymore.
pub(super) fn run(client_id: &str, is_wanted: impl Fn() -> bool) -> Result<Tokens> {
   // Spotify accepts other ports too, so it's fine if this one is taken.
   let listener = TcpListener::bind(("127.0.0.1", PORT)).or_else(|_| TcpListener::bind("127.0.0.1:0"))?;
   let port = listener.local_addr()?.port();
   let attempt = Attempt::new(client_id, port)?;
   // Not Spotify's address itself, because explorer.exe has trouble with long ones.
   open(&format!("http://127.0.0.1:{port}/"));
   let code = wait_for_code(&listener, &attempt, is_wanted)?;
   spotify::trade(
      &agent(),
      spotify::TOKENS,
      client_id,
      &code,
      &attempt.redirect,
      &attempt.verifier,
   )
   .map_err(|refused| anyhow!("Spotify refused the code: {refused:?}"))
}

pub(super) fn wait_for_code(
   listener: &TcpListener,
   attempt: &Attempt,
   is_wanted: impl Fn() -> bool,
) -> Result<String> {
   listener.set_nonblocking(true)?;
   let started = Instant::now();
   while is_wanted() {
      if started.elapsed() > PATIENCE {
         bail!("nobody answered in the browser");
      }
      match listener.accept() {
         Ok((stream, _)) => {
            // Browsers like to open connections that they don't use.
            if let Ok(Some(answer)) = answer(stream, attempt) {
               return answer;
            }
         },
         Err(e) if e.kind() == ErrorKind::WouldBlock => {
            std::thread::sleep(Duration::from_millis(50));
         },
         Err(e) => return Err(e).context("the web server"),
      }
   }
   bail!("not needed anymore")
}

/// The outer error only means that this one connection didn't work.
fn answer(mut stream: TcpStream, attempt: &Attempt) -> Result<Option<Result<String>>> {
   stream.set_nonblocking(false)?;
   stream.set_read_timeout(Some(Duration::from_secs(2)))?;
   let mut lines = BufReader::new(stream.try_clone()?.take(MAX_REQUEST_BYTES)).lines();
   let first = lines.next().context("empty request")??;
   // Some browsers complain if nobody reads the rest.
   for line in lines {
      if line?.is_empty() {
         break;
      }
   }
   let (head, text, result) = match attempt.understand(&first) {
      Request::Start => (format!("302 Found\r\nLocation: {}", attempt.question()?), "", None),
      Request::Done(code) => {
         ("200 OK".to_owned(), say("Done! You can close this and go back to Discord."), Some(Ok(code)))
      },
      Request::Refused(why) => {
         let text = say("Spotify didn't give the permission. Go back to Discord to try it again.");
         ("200 OK".to_owned(), text, Some(Err(anyhow!("Spotify said {why}"))))
      },
      Request::Other => ("404 Not Found".to_owned(), "", None),
   };
   // The code is valid even if the browser doesn't wait for this.
   let _ = write!(
      stream,
      "HTTP/1.1 {head}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: \
       close\r\n\r\n{text}",
      text.len()
   );
   Ok(result)
}
