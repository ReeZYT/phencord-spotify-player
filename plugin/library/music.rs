//! Songs, and what they are in.

use serde::{
   Deserialize,
   Serialize,
};

use super::{
   Filter,
   super::{
      language::say,
      state::Song,
   },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in super::super) enum Kind {
   /// The songs with a heart. Spotify has no link for them.
   Liked,
   Playlist,
   Album,
   /// The most popular songs, and the albums below them.
   Artist,
   /// A podcast, its episodes are treated like songs.
   Show,
   /// Songs that fit to another one, its id is the link of that. See `radio`.
   Radio,
}

/// Anything with songs in it.
#[derive(Clone, Debug, Serialize, Deserialize)]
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
   /// What somebody has written about the playlist, or the year of an album.
   #[serde(default)]
   pub(in super::super) about:     String,
   /// Whether it's on the profile of its owner, if we know.
   #[serde(default)]
   pub(in super::super) is_public: Option<bool>,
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
         about: String::new(),
         is_public: None,
      }
   }

   /// Its name as it's shown. The liked songs have none of their own.
   pub(in super::super) fn title(&self) -> &str {
      if self.kind == Kind::Liked { say(&self.name) } else { &self.name }
   }

   /// What a pinned list is saved as. The liked songs have no link, and a radio can't be
   /// pinned.
   pub(in super::super) fn pin(&self) -> Option<String> {
      if self.kind == Kind::Liked { Some("liked".to_owned()) } else { self.uri() }
   }

   /// `None` for the liked songs, and for the radio because Spotify doesn't know ours.
   pub(super) fn uri(&self) -> Option<String> {
      match self.kind {
         Kind::Liked | Kind::Radio => None,
         Kind::Playlist => Some(format!("spotify:playlist:{}", self.id)),
         Kind::Album => Some(format!("spotify:album:{}", self.id)),
         Kind::Artist => Some(format!("spotify:artist:{}", self.id)),
         Kind::Show => Some(format!("spotify:show:{}", self.id)),
      }
   }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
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
   /// Only for podcasts.
   #[serde(default)]
   pub(in super::super) episode:     Option<Episode>,
   /// When it was added to the playlist, like `2026-12-30T18:02:00Z`.
   #[serde(skip)]
   pub(in super::super) added:       String,
   /// How many songs come before it in the playlist, also the ones we can't show.
   #[serde(skip)]
   pub(super) place:                 u64,
}

/// What an episode of a podcast has and a song doesn't.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(in super::super) struct Episode {
   /// Like `2026-12-30`.
   pub(in super::super) released:    String,
   /// How far you got, 0 also if Spotify doesn't tell us.
   pub(in super::super) heard_ms:    u64,
   pub(in super::super) is_finished: bool,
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
         duration_ms: song.duration_ms,
         ..Self::default()
      })
   }

   /// Where to go on in a podcast.
   pub(super) fn resume_ms(&self) -> Option<u64> {
      let episode = self.episode.as_ref().filter(|episode| !episode.is_finished)?;
      Some(episode.heard_ms).filter(|&ms| ms > 0)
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
         duration_ms: 222_000,
         ..Self::default()
      }
   }
}

#[cfg(test)]
impl Tracks {
   /// Songs with these titles, and there are no other ones.
   pub(in super::super) fn for_tests(titles: &[&str]) -> Self {
      let song = |(title, place): (&&str, u64)| {
         Track {
            place,
            ..Track::for_tests(title)
         }
      };
      Self {
         items: titles.iter().zip(0..).map(song).collect(),
         total: Some(titles.len() as u64),
         ..Self::default()
      }
   }
}

/// Something on the home page or in the recent searches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(in super::super) enum Item {
   Song(Track),
   List(List),
   /// Words that were searched for. They are only in the recent searches.
   Search(String),
}

impl Item {
   /// Also if Spotify has changed its name or cover in the meantime.
   pub(super) fn is_same(&self, other: &Self) -> bool {
      match (self, other) {
         (Self::Song(one), Self::Song(other)) => one.uri == other.uri,
         (Self::List(one), Self::List(other)) => one == other,
         (Self::Search(one), Self::Search(other)) => one.to_lowercase() == other.to_lowercase(),
         _ => false,
      }
   }

   pub(in super::super) const fn cover_url(&self) -> Option<&String> {
      match self {
         Self::Song(track) => track.cover_url.as_ref(),
         Self::List(list) => list.cover_url.as_ref(),
         Self::Search(_) => None,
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
   pub(in super::super) sections: Vec<Section>,
}

/// What an artist has made, on their page every kind has its own part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Release {
   Album,
   Single,
   /// Songs on the albums of somebody else.
   Guest,
}

impl Release {
   pub(super) const ALL: [Self; 3] = [Self::Album, Self::Single, Self::Guest];
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Section {
   pub(in super::super) release: Release,
   pub(in super::super) items:   Vec<List>,
   /// Where the next ones start, `None` if that's all.
   pub(in super::super) next:    Option<u64>,
   /// Whether all of them are shown and not only the first row.
   pub(in super::super) is_open: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Found {
   /// What Spotify thinks was meant.
   pub(in super::super) best:   Option<Item>,
   pub(in super::super) tracks: Vec<Track>,
   pub(in super::super) lists:  Vec<List>,
   /// The filters that have more, and where that starts.
   pub(in super::super) next:   Vec<(Filter, u64)>,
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
