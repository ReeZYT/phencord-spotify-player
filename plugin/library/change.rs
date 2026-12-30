//! The requests that change your lists, and the one that reads all of their songs.
//! Changing them only works with a login of our own, see `account`.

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
const ONLY_LINKS: &str =
   "next,offset,limit,items(item(type,name,uri,linked_from(uri)),track(type,name,uri,linked_from(uri)))";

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

   pub(super) fn rename(&mut self, list: &List, name: &str) -> Result<(), Problem> {
      let body = json!({ "name": name });
      self.request("PUT", &format!("/playlists/{}", list.id), &[], Some(&body)).map(|_| ())
   }

   /// Spotify keeps it for 90 days, but only its website can bring it back.
   pub(super) fn delete(&mut self, list: &List) -> Result<(), Problem> {
      let link = list.uri().ok_or(Problem::NotFound)?;
      self.request("DELETE", "/me/library", &[("uris", &link)], None).map(|_| ())
   }

   pub(super) fn version(&mut self, list: &List) -> Result<Option<String>, Problem> {
      let answer = self.get(&format!("/playlists/{}", list.id), &[("fields", "snapshot_id")])?;
      Ok(text(&answer["snapshot_id"]))
   }

   /// Moves the song at `from` in front of the one at `before`. Returns the same as `add`.
   pub(super) fn move_song(&mut self, list: &List, from: u64, before: u64) -> Result<Option<String>, Problem> {
      let body = json!({ "range_start": from, "insert_before": before });
      let answer = self.request("PUT", &format!("/playlists/{}/items", list.id), &[], Some(&body))?;
      Ok(text(&answer["snapshot_id"]))
   }

   /// Only the song at this position, and how many there are.
   pub(super) fn song_at(&mut self, list: &List, place: u64) -> Result<Tracks, Problem> {
      let fields = format!("total,{ONLY_LINKS}");
      Ok(answers::tracks(&self.playlist_page(list, place, 1, Some(&fields))?, list))
   }

   /// Like `tracks`, but only good for knowing which songs are in there.
   pub(super) fn links(&mut self, list: &List, offset: u64) -> Result<Tracks, Problem> {
      if list.kind != Kind::Playlist {
         return self.tracks(list, offset);
      }
      Ok(answers::tracks(&self.playlist_page(list, offset, PAGE, Some(ONLY_LINKS))?, list))
   }

   /// Everything about the songs, or only these `fields`.
   pub(super) fn playlist_page(
      &mut self,
      list: &List,
      offset: u64,
      limit: u64,
      fields: Option<&str>,
   ) -> Result<Value, Problem> {
      let (limit, offset) = (limit.to_string(), offset.to_string());
      let mut query = vec![("limit", limit.as_str()), ("offset", offset.as_str())];
      query.extend(fields.map(|fields| ("fields", fields)));
      // The new name first, the old one still works for some apps.
      match self.get(&format!("/playlists/{}/items", list.id), &query) {
         Err(Problem::NotFound | Problem::NotAllowed) => self.get(&format!("/playlists/{}/tracks", list.id), &query),
         result => result,
      }
   }
}
