//! The requests that change your lists, and the one that reads all of their songs.
//! They only work with a login of our own, see `account`.

use serde_json::{
   Value,
   json,
};

use super::{
   super::source::text,
   Kind,
   List,
   PAGE,
   Tracks,
   answers,
   web::{
      Problem,
      Web,
   },
};

/// Without the rest it's a lot faster.
const ONLY_LINKS: &str = "next,offset,limit,items(item(type,name,uri,linked_from(uri)))";

impl Web {
   /// Returns the new [`List::version`] if Spotify tells us.
   pub(super) fn add(&mut self, list: &List, link: &str) -> Result<Option<String>, Problem> {
      self.edit("POST", "PUT", list, link, json!({ "uris": [link] }))
   }

   /// `link` has to be the one that Spotify saved in the list.
   pub(super) fn remove(&mut self, list: &List, link: &str) -> Result<Option<String>, Problem> {
      self.edit("DELETE", "DELETE", list, link, json!({ "items": [{ "uri": link }] }))
   }

   fn edit(
      &mut self,
      for_playlist: &str,
      for_liked: &str,
      list: &List,
      link: &str,
      body: Value,
   ) -> Result<Option<String>, Problem> {
      let answer = if list.kind == Kind::Liked {
         self.request(for_liked, "/me/library", &[("uris", link)], None)
      } else {
         let path = format!("/playlists/{}/items", list.id);
         self.request(for_playlist, &path, &[], Some(&body))
      }?;
      Ok(text(&answer["snapshot_id"]))
   }

   /// Makes a new private playlist.
   pub(super) fn create(&mut self, name: &str) -> Result<List, Problem> {
      let body = json!({ "name": name, "public": false });
      let answer = self.request("POST", "/me/playlists", &[], Some(&body))?;
      answers::playlist(&answer).ok_or(Problem::NotFound)
   }

   /// Like `tracks`, but only good for knowing which songs are in there.
   pub(super) fn links(&mut self, list: &List, offset: u64) -> Result<Tracks, Problem> {
      if list.kind != Kind::Playlist {
         return self.tracks(list, offset);
      }
      let page = self.request(
         "GET",
         &format!("/playlists/{}/items", list.id),
         &[
            ("limit", &PAGE.to_string()),
            ("offset", &offset.to_string()),
            ("fields", ONLY_LINKS),
         ],
         None,
      )?;
      Ok(answers::tracks(&page, list))
   }
}
