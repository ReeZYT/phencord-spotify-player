//! Songs, and what they are in.

use super::super::state::Song;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Kind {
   /// The songs with a heart. Spotify has no link for them.
   Liked,
   Playlist,
   Album,
   /// The most popular songs, and the albums below them.
   Artist,
}

/// Anything with songs in it.
#[derive(Clone, Debug)]
pub(in super::super) struct List {
   pub(in super::super) kind:      Kind,
   pub(in super::super) id:        String,
   pub(in super::super) name:      String,
   /// Whose it is, empty for artists.
   pub(in super::super) by:        String,
   /// The id of that account, only for playlists.
   pub(in super::super) owner:     String,
   pub(in super::super) cover_url: Option<String>,
   /// How many songs are in it, if we know.
   pub(in super::super) count:     Option<u64>,
   /// Something else as soon as other songs are in it.
   pub(in super::super) version:   String,
}

/// It's still the same one after it was changed.
impl PartialEq for List {
   fn eq(&self, other: &Self) -> bool {
      (self.kind, &self.id) == (other.kind, &other.id)
   }
}

impl Eq for List {}

impl List {
   /// Without anything that isn't needed to ask Spotify for its songs.
   pub(in super::super) fn new(kind: Kind, id: impl Into<String>, name: impl Into<String>) -> Self {
      Self {
         kind,
         id: id.into(),
         name: name.into(),
         by: String::new(),
         owner: String::new(),
         cover_url: None,
         count: None,
         version: String::new(),
      }
   }

   /// Whether the song is played from this list.
   pub(in super::super) fn is_source_of(&self, song: &Song) -> bool {
      self.uri().is_some_and(|link| song.context.as_ref() == Some(&link))
   }

   /// `None` for the liked songs.
   pub(super) fn uri(&self) -> Option<String> {
      match self.kind {
         Kind::Liked => None,
         Kind::Playlist => Some(format!("spotify:playlist:{}", self.id)),
         Kind::Album => Some(format!("spotify:album:{}", self.id)),
         Kind::Artist => Some(format!("spotify:artist:{}", self.id)),
      }
   }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Track {
   pub(in super::super) uri:         String,
   /// Its link in the playlist. Spotify can play another version than that.
   pub(super) saved_as:              String,
   pub(in super::super) title:       String,
   pub(in super::super) artist:      String,
   pub(in super::super) album:       String,
   pub(super) album_id:               Option<String>,
   pub(in super::super) duration_ms: u64,
   pub(in super::super) cover_url:   Option<String>,
}

impl Track {
   /// `None` if we don't know the link of the song.
   pub(super) fn playing(song: &Song) -> Option<Self> {
      let link = song.link.as_ref().filter(|link| link.starts_with("spotify:track:"))?;
      Some(Self {
         uri:         link.clone(),
         saved_as:    link.clone(),
         title:       song.title.clone(),
         artist:      song.artist.clone(),
         album:       song.album.clone(),
         album_id:    None,
         duration_ms: song.duration_ms,
         cover_url:   None,
      })
   }

   /// How sure it is that this is the song, `None` if it's another one. Spotify
   /// likes to play the same song from another album, then its link is different
   /// and often its length too.
   pub(super) fn likeness(&self, song: &Song) -> Option<u8> {
      if song.link.as_ref() == Some(&self.uri) {
         return Some(3);
      }
      if song.is_idle || self.title != song.title {
         return None;
      }
      if self.album == song.album {
         return Some(2);
      }
      let shares_artist = self.artist.split(", ").any(|name| song.artist.split(", ").any(|other| other == name));
      shares_artist.then_some(1)
   }
}

#[cfg(test)]
impl Track {
   pub(in super::super) fn for_tests(title: &str) -> Self {
      Self {
         uri:         format!("spotify:track:{title}"),
         saved_as:    format!("spotify:track:{title}"),
         title:       title.to_owned(),
         artist:      String::new(),
         album:       String::new(),
         album_id:    None,
         duration_ms: 222_000,
         cover_url:   None,
      }
   }
}

/// The songs of a list as far as they are loaded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Tracks {
   pub(in super::super) items: Vec<Track>,
   /// Where the next ones start, `None` if that's all.
   pub(in super::super) next:  Option<u64>,
   /// How many the whole list has, if Spotify says so.
   pub(in super::super) total: Option<u64>,
   /// Only for artists.
   pub(in super::super) albums: Vec<List>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Found {
   pub(in super::super) tracks: Vec<Track>,
   pub(in super::super) lists:  Vec<List>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) enum Load<T> {
   Loading,
   Ready(T),
   Failed(String),
}

impl<T> Load<T> {
   pub(in super::super) const fn ready(&self) -> Option<&T> {
      match self {
         Self::Ready(value) => Some(value),
         _ => None,
      }
   }
}
