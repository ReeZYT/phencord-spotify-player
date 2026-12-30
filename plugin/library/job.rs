//! What the thread of the big player can be told to do.

use super::{
   Device,
   Kind,
   List,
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
   Search(String),
   Play(Play),
   /// The liked songs have no link, so they have to be loaded before that.
   PlayLiked(List),
   /// Puts a song that fits to the playlist with this link into the queue.
   Suggest(String),
   /// Opens the album or the artist of the song.
   GoTo { track: Track, kind: Kind },
   /// Plays it after the current song.
   Queue(Track),
   /// Lets the music come out there.
   MoveTo(Device),
   Remove { track: Track, list: List },
   /// Adds the song to these lists, or removes it from the ones that have it.
   Save { track: Track, lists: Vec<List> },
   Create { name: String, track: Track },
   Rename { list: List, name: String },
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
}
