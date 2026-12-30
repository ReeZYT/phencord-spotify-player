//! There are several text fields, but only one at a time can be used. This knows which
//! one that is and what is in it.

use super::{
   Job,
   Load,
   Shelf,
   shared,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Field {
   /// At the top of the big player.
   Search,
   /// Above the songs of a playlist.
   Songs,
   /// In the window that asks which playlists a song should be in.
   Picker,
   /// The new name of a playlist.
   Name,
}

impl Shelf {
   pub(in super::super) fn field(&self) -> Field {
      if self.picker.is_some() {
         Field::Picker
      } else if self.new_name.is_some() {
         Field::Name
      } else if self.order.is_chosen && self.can_sort() {
         Field::Songs
      } else {
         Field::Search
      }
   }

   /// What is in that field.
   pub(in super::super) fn typed(&self) -> &str {
      let picked = self.picker.as_ref().map(|picker| &picker.query);
      let name = self.new_name.as_ref().map(|name| &name.text);
      match self.field() {
         Field::Search => &self.query,
         Field::Songs => &self.order.words,
         Field::Picker => picked.unwrap_or(&self.query),
         Field::Name => name.unwrap_or(&self.query),
      }
   }
}

/// Somebody clicked into the search field, or into the one above the songs. Returns
/// whether the other one was used before.
pub(in super::super) fn type_in(is_for_songs: bool) -> bool {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return false;
   };
   let before = shelf.field();
   if matches!(before, Field::Search | Field::Songs) {
      shelf.order.is_chosen = is_for_songs;
      shelf.is_recent_open &= !is_for_songs;
   }
   shelf.field() != before
}

/// The recent searches belong to the search field.
pub(in super::super) fn show_recent() {
   if let Some(shelf) = shared().shelf.as_mut().filter(|shelf| shelf.field() == Field::Search) {
      shelf.is_recent_open = true;
   }
}

/// This is in the text field now.
pub(in super::super) fn search(text: &str) {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return;
   };
   match shelf.field() {
      Field::Search => {},
      Field::Songs => {
         text.clone_into(&mut shelf.order.words);
         shared.load_rest();
         // Other covers are on the screen now.
         super::wake_up();
         return;
      },
      Field::Picker => {
         if let Some(picker) = &mut shelf.picker {
            text.clone_into(&mut picker.query);
         }
         return;
      },
      Field::Name => {
         if let Some(name) = &mut shelf.new_name {
            text.clone_into(&mut name.text);
         }
         return;
      },
   }
   if shelf.query == text {
      return;
   }
   let is_new = !shelf.is_searching() || shelf.found.ready().is_none();
   let finished = if text.is_empty() { shelf.finish_search() } else { None };
   text.clone_into(&mut shelf.query);
   shelf.has_clicked_result = false;
   if is_new {
      shelf.found = Load::Loading;
   }
   shelf.notice = None;
   shared.jobs.retain(|job| !matches!(job, Job::Search(_)));
   finished.into_iter().for_each(|job| shared.add(job));
   if !text.trim().is_empty() {
      shared.add(Job::Search(text.to_owned()));
   }
   super::wake_up();
}
