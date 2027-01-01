//! The order of your lists on the left. Spotify doesn't tell other apps how it's sorted
//! there and what is pinned, so this is our own one.

use super::{
   super::{
      preferences,
      text::plain,
   },
   Kind,
   List,
   Shelf,
   shared,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum OwnSort {
   /// The order that we get from Spotify.
   #[default]
   Spotify,
   /// What you have played last is first.
   Played,
   Name,
   /// Who made it.
   Creator,
}

impl OwnSort {
   /// In the order of the menu.
   pub(in super::super) const ALL: [Self; 4] = [Self::Spotify, Self::Played, Self::Name, Self::Creator];

   /// How it's saved.
   pub(in super::super) const fn code(self) -> &'static str {
      match self {
         Self::Spotify => "spotify",
         Self::Played => "played",
         Self::Name => "name",
         Self::Creator => "creator",
      }
   }
}

impl Shelf {
   pub(in super::super) fn is_pinned(&self, list: &List) -> bool {
      list.pin().is_some_and(|pin| preferences::current().pins.contains(&pin))
   }

   /// Positions in [`Self::own`] in the order they are shown, the pinned ones first.
   pub(in super::super) fn own_order(&self) -> Vec<usize> {
      let lists = self.own().ready().map_or(&[][..], Vec::as_slice);
      let preferences = preferences::current();
      let words = plain(&self.own_query);
      let words: Vec<_> = words.split_whitespace().collect();
      let is_wanted = |index: &usize| {
         let list = &lists[*index];
         let text = plain(&format!("{} {}", list.title(), list.by));
         words.iter().all(|word| text.contains(word))
      };
      let mut order: Vec<_> = (0..lists.len()).filter(is_wanted).collect();
      match preferences.own_sort {
         OwnSort::Spotify => {},
         OwnSort::Played => order.sort_by_key(|&index| self.home.played(&lists[index])),
         OwnSort::Name => order.sort_by_cached_key(|&index| plain(lists[index].title())),
         OwnSort::Creator => {
            order.sort_by_cached_key(|&index| {
               let list = &lists[index];
               // Artists are made by nobody.
               (list.kind != Kind::Liked, plain(&list.by), plain(list.title()))
            });
         },
      }
      let pin = |index: usize| {
         let link = lists[index].pin()?;
         preferences.pins.iter().position(|pin| *pin == link)
      };
      order.sort_by_key(|&index| pin(index).unwrap_or(usize::MAX));
      order
   }
}

/// `index` is a position in [`OwnSort::ALL`].
pub(in super::super) fn sort_own(index: u64) {
   if let Some(shelf) = &mut shared().shelf {
      shelf.dialog = None;
   }
   if let Some(&sort) = OwnSort::ALL.get(index as usize) {
      preferences::change(|preferences| preferences.own_sort = sort);
   }
}

#[cfg(test)]
mod tests {
   use super::{
      super::{
         super::tests::lock,
         Load,
         tests::a_list,
      },
      *,
   };

   #[test]
   fn pinned_lists_are_always_first() {
      let _lock = lock();
      let by = |name: &str, by: &str| {
         List {
            by: by.to_owned(),
            ..a_list(Kind::Playlist, name)
         }
      };
      let mut shelf = Shelf {
         lists: Load::Ready(vec![a_list(Kind::Liked, ""), by("Zug", "Anna"), by("Älter", "Zoe"), by("Mix", "Anna")]),
         ..Shelf::empty()
      };
      assert_eq!(shelf.own_order(), [0, 1, 2, 3]);
      preferences::pin("spotify:playlist:Mix");
      assert_eq!(shelf.own_order(), [3, 0, 1, 2]);
      assert!(shelf.is_pinned(&by("Mix", "")) && !shelf.is_pinned(&by("Zug", "")));
      preferences::change(|preferences| preferences.own_sort = OwnSort::Name);
      assert_eq!(shelf.own_order(), [3, 0, 2, 1]);
      preferences::change(|preferences| preferences.own_sort = OwnSort::Creator);
      assert_eq!(shelf.own_order(), [3, 0, 1, 2]);
      preferences::pin("spotify:playlist:Mix");
      assert_eq!(shelf.own_order(), [0, 3, 1, 2]);
      shelf.own_query = "anna alter".to_owned();
      assert!(shelf.own_order().is_empty());
      shelf.own_query = "zoe ALTER".to_owned();
      assert_eq!(shelf.own_order(), [2]);
      preferences::change(|preferences| preferences.own_sort = OwnSort::Spotify);
   }
}
