//! Your account at Spotify, as far as it tells other apps about it.

use serde_json::Value;

use super::{
   super::source::{
      cover_url,
      text,
   },
   web::{
      Problem,
      Web,
   },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Profile {
   pub(in super::super) id:      String,
   pub(in super::super) name:    String,
   pub(in super::super) picture: Option<String>,
}

impl Profile {
   fn read(me: &Value) -> Option<Self> {
      let id = text(&me["id"])?;
      Some(Self {
         name: text(&me["display_name"]).unwrap_or_else(|| id.clone()),
         picture: cover_url(&me["images"]),
         id,
      })
   }

   /// Its page at Spotify.
   pub(in super::super) fn link(&self) -> String {
      format!("https://open.spotify.com/user/{}", self.id)
   }
}

impl Web {
   pub(super) fn profile(&mut self) -> Result<Profile, Problem> {
      Profile::read(&self.get("/me", &[])?).ok_or(Problem::NotFound)
   }
}
