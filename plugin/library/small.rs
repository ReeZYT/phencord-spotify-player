//! What the small player knows about the song that plays: whether you like it, and
//! whether it's in one of your playlists.

use std::time::Duration;

use super::{
   super::{
      account,
      state::Song,
   },
   shared,
};

/// You can like songs on your phone too, so look for changes after this.
const OLD: Duration = Duration::from_mins(10);
/// The same if it didn't work, there could be no internet yet.
const TRY_AGAIN: Duration = Duration::from_mins(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Saved {
   /// `None` if we haven't read the liked songs yet.
   pub(in super::super) is_liked:       Option<bool>,
   pub(in super::super) is_in_playlist: bool,
}

/// `None` if nobody is signed in, or if it isn't a song.
pub(in super::super) fn saved(song: &Song) -> Option<Saved> {
   let link = song.link.as_ref().filter(|link| link.starts_with("spotify:track:"))?;
   let shared = shared();
   let shelf = shared.shelf.as_ref().filter(|shelf| shelf.can_add())?;
   Some(Saved {
      is_liked:       shelf.is_liked(link),
      is_in_playlist: shelf.is_saved(link),
   })
}

/// Loads your lists while the big player is closed. Can be called all the time.
pub(in super::super) fn keep_up() {
   if !account::is_signed_in() {
      return;
   }
   let mut shared = shared();
   let has_worked = shared.shelf.as_ref().is_some_and(|shelf| shelf.can_add() && shelf.lists.ready().is_some());
   let pause = if has_worked { OLD } else { TRY_AGAIN };
   if shared.is_open || shared.asked_at.is_some_and(|time| time.elapsed() < pause) {
      return;
   }
   shared.shelf_or_new();
   shared.load_lists();
}

/// Whether the window that asks for playlists is open, it also exists without the big
/// player.
pub(in super::super) fn is_picking() -> bool {
   shared().shelf.as_ref().is_some_and(|shelf| shelf.picker.is_some())
}
