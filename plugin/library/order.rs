//! Looks for songs in the opened playlist and sorts them. `Tracks` always has them in
//! the order of the playlist, this only says which ones are shown and where.

use super::{
   Kind,
   Page,
   Shared,
   Shelf,
   super::text::plain,
   shared,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum SortBy {
   /// The order that the playlist has in Spotify.
   #[default]
   Playlist,
   Title,
   Artist,
   /// The newest ones first.
   Added,
   Album,
   Length,
}

impl SortBy {
   /// In the order of the menu.
   pub(in super::super) const ALL: [Self; 6] =
      [Self::Playlist, Self::Title, Self::Artist, Self::Added, Self::Album, Self::Length];
}

/// How the opened playlist is shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Order {
   pub(in super::super) by:          SortBy,
   pub(in super::super) is_reversed: bool,
   /// Only songs with these words are shown.
   pub(in super::super) words:       String,
   /// Whether the text field for that was used last, see `typing`.
   pub(super) is_chosen:             bool,
}

impl Order {
   pub(in super::super) fn has_words(&self) -> bool {
      !self.words.trim().is_empty()
   }
}

impl Shelf {
   /// Whether the songs in the middle are the ones of a playlist.
   pub(in super::super) fn can_sort(&self) -> bool {
      let opened = self.opened.as_ref().filter(|_| self.page() == Page::Opened);
      opened.is_some_and(|(list, _)| matches!(list.kind, Kind::Playlist | Kind::Liked))
   }

   pub(in super::super) fn is_sorted(&self) -> bool {
      self.can_sort() && self.order.by != SortBy::Playlist
   }

   /// Whether something is different than in the playlist itself.
   pub(in super::super) fn is_ordered(&self) -> bool {
      self.is_sorted() || (self.can_sort() && self.order.has_words())
   }

   /// Positions in [`Self::tracks`] in the order they are shown.
   pub(in super::super) fn order(&self) -> Vec<usize> {
      let tracks = self.tracks();
      let mut order: Vec<_> = (0..tracks.len()).collect();
      if !self.is_ordered() {
         return order;
      }
      let words = plain(&self.order.words);
      let words: Vec<_> = words.split_whitespace().collect();
      if !words.is_empty() {
         order.retain(|&index| {
            let track = &tracks[index];
            let text = plain(&format!("{} {} {}", track.title, track.artist, track.album));
            words.iter().all(|word| text.contains(word))
         });
      }
      match self.order.by {
         SortBy::Playlist => {},
         SortBy::Title => order.sort_by_cached_key(|&index| plain(&tracks[index].title)),
         SortBy::Artist => {
            order.sort_by_cached_key(|&index| [&tracks[index].artist, &tracks[index].title].map(|text| plain(text)));
         },
         SortBy::Added => order.sort_by(|&one, &other| tracks[other].added.cmp(&tracks[one].added)),
         // The songs of an album stay together.
         SortBy::Album => order.sort_by_cached_key(|&index| plain(&tracks[index].album)),
         SortBy::Length => order.sort_by_key(|&index| tracks[index].duration_ms),
      }
      if self.order.is_reversed {
         order.reverse();
      }
      order
   }
}

/// `index` is a position in [`SortBy::ALL`]. The same one again turns it around.
pub(in super::super) fn sort_by(index: u64) {
   let mut shared = shared();
   if let Some((shelf, &by)) = shared.shelf.as_mut().zip(SortBy::ALL.get(index as usize)) {
      let order = &mut shelf.order;
      order.is_reversed = by != SortBy::Playlist && order.by == by && !order.is_reversed;
      order.by = by;
      shelf.dialog = None;
   }
   shared.load_rest();
}

/// A heading above the songs was clicked. The third click on the same one goes back to the
/// order of the playlist, `index` is the same as for `sort_by`.
pub(in super::super) fn sort_column(index: u64) {
   let is_done = {
      let shared = shared();
      let order = shared.shelf.as_ref().map(|shelf| &shelf.order);
      order.is_some_and(|order| order.is_reversed && SortBy::ALL.get(index as usize) == Some(&order.by))
   };
   sort_by(if is_done { 0 } else { index });
}

impl Shared {
   /// Songs can only be sorted and found if all of them are there. Every page that was
   /// loaded calls this again.
   pub(super) fn load_rest(&mut self) {
      if self.shelf.as_ref().is_some_and(|shelf| shelf.is_ordered() || shelf.marked.wants_all) {
         self.load_more();
      }
   }
}
