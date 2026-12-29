//! Asks Spotify for tokens.
//! <https://developer.spotify.com/documentation/web-api/tutorials/code-pkce-flow>

use std::io::Read as _;

use serde_json::Value;

use super::super::source::now_ms;

pub(super) const TOKENS: &str = "https://accounts.spotify.com/api/token";
const MAX_ANSWER_BYTES: u64 = 64 * 1024;

pub(super) struct Tokens {
   /// Valid for an hour.
   pub(super) access:      String,
   /// Gets a new one after that.
   pub(super) refresh:     String,
   pub(super) valid_until: u64,
}

impl Tokens {
   pub(super) fn to_renew(refresh: &str) -> Self {
      Self {
         access:      String::new(),
         refresh:     refresh.to_owned(),
         valid_until: 0,
      }
   }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Refused {
   /// The permission is gone or too old.
   SignInAgain,
   Other(String),
}

/// Trades the code from the browser for tokens.
pub(super) fn trade(
   agent: &ureq::Agent,
   url: &str,
   client_id: &str,
   code: &str,
   redirect: &str,
   verifier: &str,
) -> Result<Tokens, Refused> {
   ask(agent, url, "", &[
      ("grant_type", "authorization_code"),
      ("code", code),
      ("redirect_uri", redirect),
      ("client_id", client_id),
      ("code_verifier", verifier),
   ])
}

pub(super) fn renew(
   agent: &ureq::Agent,
   url: &str,
   client_id: &str,
   refresh: &str,
) -> Result<Tokens, Refused> {
   ask(agent, url, refresh, &[
      ("grant_type", "refresh_token"),
      ("refresh_token", refresh),
      ("client_id", client_id),
   ])
}

/// `refresh` is the old token, Spotify doesn't always send a new one.
fn ask(
   agent: &ureq::Agent,
   url: &str,
   refresh: &str,
   form: &[(&str, &str)],
) -> Result<Tokens, Refused> {
   let answer = match agent.post(url).send_form(form) {
      Ok(answer) => read(answer),
      Err(ureq::Error::Status(status, answer)) => {
         // Only a short word like `invalid_grant`, no tokens.
         let answer = read(answer);
         let why = answer["error"].as_str().unwrap_or("no reason given");
         return Err(match why {
            "invalid_grant" => Refused::SignInAgain,
            why => Refused::Other(format!("status {status}, {why}")),
         });
      },
      Err(ureq::Error::Transport(e)) => return Err(Refused::Other(e.kind().to_string())),
   };
   let text = |key: &str| answer[key].as_str().filter(|text| !text.is_empty());
   let access = text("access_token").ok_or_else(|| Refused::Other("no token".to_owned()))?;
   let seconds = answer["expires_in"].as_u64().unwrap_or(3_600);
   Ok(Tokens {
      access:      access.to_owned(),
      refresh:     text("refresh_token").unwrap_or(refresh).to_owned(),
      valid_until: now_ms() + seconds * 1_000,
   })
}

fn read(answer: ureq::Response) -> Value {
   serde_json::from_reader(answer.into_reader().take(MAX_ANSWER_BYTES)).unwrap_or_default()
}
