//! Marks several songs, so that something can be done with all of them at once. It works
//! like in Spotify and in the folders of Windows: a click marks one, with Ctrl it's one
//! more, and with Shift everything up to there.

use super::{
   Page,
   Shelf,
   Track,
   shared,
};

/// Positions in [`Shelf::tracks`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Marked {
   songs:  Vec<u64>,
   /// Where the last click was without Shift.
   anchor: Option<u64>,
   /// All of them should be marked as soon as they are loaded.
   pub(super) wants_all: bool,
}

impl Marked {
   pub(in super::super) fn has(&self, index: u64) -> bool {
      self.songs.contains(&index)
   }

   pub(in super::super) fn count(&self) -> usize {
      self.songs.len()
   }

   pub(super) fn only(&mut self, index: u64) {
      *self = Self {
         songs: vec![index],
         anchor: Some(index),
         wants_all: false,
      };
   }

   pub(super) fn clear(&mut self) {
      *self = Self::default();
   }
}

impl Shelf {
   /// The marked songs if this is one of them, otherwise only this one. In the order they
   /// are shown.
   pub(in super::super) fn with_marked(&self, index: u64) -> Vec<u64> {
      if !self.marked.has(index) {
         return vec![index];
      }
      let order = self.order().into_iter().map(|index| index as u64);
      order.filter(|&index| self.marked.has(index)).collect()
   }

   /// The songs at these positions.
   pub(super) fn tracks_at(&self, indexes: &[u64]) -> Vec<Track> {
      indexes.iter().filter_map(|&index| self.tracks().get(index as usize).cloned()).collect()
   }

   pub(super) fn mark_all(&mut self) {
      let all: Vec<_> = self.order().into_iter().map(|index| index as u64).collect();
      let is_everything = self.page() != Page::Opened || self.opened_tracks().is_none_or(|tracks| tracks.next.is_none());
      self.marked = Marked {
         anchor: all.first().copied(),
         songs: all,
         wants_all: !is_everything,
      };
   }
}

/// A song was clicked.
pub(in super::super) fn mark(index: u64, has_ctrl: bool, has_shift: bool) {
   let mut shared = shared();
   let Some(shelf) = shared.shelf.as_mut().filter(|shelf| (index as usize) < shelf.tracks().len()) else {
      return;
   };
   shelf.marked.wants_all = false;
   let anchor = shelf.marked.anchor.filter(|_| has_shift);
   if let Some(anchor) = anchor {
      let order = shelf.order();
      let place = |index: u64| order.iter().position(|&other| other as u64 == index);
      if let Some((from, to)) = place(anchor).zip(place(index)) {
         let range = order[from.min(to)..=from.max(to)].iter().map(|&index| index as u64);
         if has_ctrl {
            let new: Vec<_> = range.filter(|&index| !shelf.marked.has(index)).collect();
            shelf.marked.songs.extend(new);
         } else {
            shelf.marked.songs = range.collect();
         }
         return;
      }
   }
   let marked = &mut shelf.marked;
   marked.anchor = Some(index);
   match marked.songs.iter().position(|&other| other == index) {
      Some(place) if has_ctrl => {
         marked.songs.remove(place);
      },
      None if has_ctrl => marked.songs.push(index),
      _ => marked.songs = vec![index],
   }
}

/// All songs in the middle. The ones that aren't loaded yet follow as soon as they are.
pub(in super::super) fn mark_all() {
   let mut shared = shared();
   if let Some(shelf) = &mut shared.shelf {
      shelf.mark_all();
   }
   shared.load_rest();
}

/// Returns `false` if there weren't at least two. One alone is only the last click.
pub(in super::super) fn unmark() -> bool {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return false;
   };
   let were_several = shelf.marked.count() > 1;
   shelf.marked.clear();
   were_several
}

#[cfg(test)]
mod tests {
   use super::{
      super::{
         super::tests::lock,
         Kind,
         Load,
         Tracks,
         current,
         show_for_tests,
         stop,
         tests::a_list,
      },
      *,
   };

   #[test]
   fn works_like_in_the_folders_of_windows() {
      let _lock = lock();
      show_for_tests(Shelf {
         opened: Some((a_list(Kind::Playlist, "party"), Load::Ready(Tracks::for_tests(&["a", "b", "c", "d", "e"])))),
         ..Shelf::empty()
      });
      let marked = || {
         let shelf = current().unwrap();
         (0..5).filter(|&index| shelf.marked.has(index)).collect::<Vec<_>>()
      };
      mark(1, false, false);
      assert_eq!(marked(), [1]);
      mark(3, false, true);
      assert_eq!(marked(), [1, 2, 3]);
      mark(0, false, true);
      assert_eq!(marked(), [0, 1], "it starts at the same one again");
      mark(4, true, false);
      mark(0, true, false);
      assert_eq!(marked(), [1, 4]);
      let shelf = current().unwrap();
      assert_eq!((shelf.with_marked(4), shelf.with_marked(2)), (vec![1, 4], vec![2]));
      mark(2, false, false);
      assert_eq!(marked(), [2]);
      assert!(!unmark());
      mark_all();
      assert!(marked().len() == 5 && unmark() && marked().is_empty());
      mark(9, false, false);
      assert!(marked().is_empty(), "there is no such song");
      stop();
   }
}
