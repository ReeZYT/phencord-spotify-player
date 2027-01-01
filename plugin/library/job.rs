//! What the thread of the big player can be told to do.

use std::path::PathBuf;

use super::{
   Device,
   Filter,
   Kind,
   List,
   Release,
   Track,
   queue,
};

/// What the thread has to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Job {
   /// The playlists and liked songs.
   LoadLists,
   /// Your albums, artists or podcasts.
   LoadMine(Kind),
   LoadQueue(queue::Moment),
   LoadTracks { list: List, offset: u64 },
   /// The next albums of an artist.
   LoadSection { artist: List, release: Release, offset: u64 },
   Search(String),
   /// More of what the search has found.
   SearchMore { query: String, filter: Filter, offset: u64 },
   /// What the music comes from, by its link.
   LoadSource(String),
   Play(Play),
   /// Puts a song that fits to the playlist with this link into the queue.
   Suggest(String),
   /// Opens the album or the artist of the song. `name` says which one of its artists, or
   /// it's the first one.
   GoTo { track: Track, kind: Kind, name: String },
   /// Plays them after the current song.
   Queue(Vec<Track>),
   /// The same with everything in it.
   QueueList(List),
   /// Lets the music come out there.
   MoveTo(Device),
   Remove { tracks: Vec<Track>, list: List },
   /// Adds the songs to these lists, or removes them from the ones that have all of them.
   Save { tracks: Vec<Track>, lists: Vec<List> },
   /// Only adds them, without the ones that are in there already.
   Add { tracks: Vec<Track>, list: List },
   Create { name: String, tracks: Vec<Track> },
   Rename { list: List, name: String },
   /// Changes the description, and who can see it.
   Describe { list: List, about: String, is_public: bool },
   /// Uses this picture as the cover of the playlist.
   Paint { list: List, file: PathBuf },
   Delete(List),
   /// Puts the song in front of the one at `before`. `count` is how many there are.
   Move { list: List, track: Track, before: u64, count: u64 },
   /// Finds out whether it's in your library, or changes that. See `keep`.
   CheckKept(List),
   Keep { list: List, is_kept: bool },
   /// Writes the recent searches into their file.
   SaveHistory,
}

/// Something that was clicked to be played.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Play {
   /// Link of the playlist or album, so that it goes on with the next song.
   pub(super) context: Option<String>,
   /// The first one is where it starts. Only this one matters if there is a
   /// `context`, and without any it starts at the beginning.
   pub(super) tracks:  Vec<String>,
   /// How many songs there are, if it can start with any of them.
   pub(super) length:  u64,
   /// The position of the first song in the `context`.
   pub(super) start:   Option<u64>,
   /// When the song has started, if it should be in step with somebody else. In ms
   /// since 1970.
   pub(super) since:   Option<u64>,
   /// Where to start in it, for podcasts that somebody has started before.
   pub(super) at_ms:   Option<u64>,
   /// The liked songs, if that is where the music comes from. Spotify has a link for them
   /// that it doesn't tell anybody about, see `liked`.
   pub(super) liked:   Option<Liked>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Liked {
   pub(super) list:  List,
   /// Id of the account that they belong to.
   pub(super) me:    String,
   /// Whether it starts with the first of the `tracks`, and not anywhere.
   pub(super) is_one: bool,
}
