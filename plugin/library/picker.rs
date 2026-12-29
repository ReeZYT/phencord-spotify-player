//! Clicks in the window that asks which playlists a song should be in. It opens
//! with the plus next to a song, and nothing changes before "Done".

use super::{
   super::state::Song,
   Job,
   Kind,
   Shelf,
   Track,
   shared,
   shelf::{
      Corner,
      Picker,
   },
};

fn change(change: impl FnOnce(&mut Shelf) -> Option<Job>) {
   let mut shared = shared();
   if let Some(job) = shared.shelf.as_mut().and_then(change) {
      shared.add(job);
   }
}

pub(super) fn open(shelf: &mut Shelf, track: Option<Track>, corner: Option<Corner>) {
   shelf.picker = track.filter(|_| shelf.can_add()).map(|track| {
      Picker {
         track,
         query: String::new(),
         toggled: Vec::new(),
         corner,
      }
   });
}

/// For a song that is on the screen.
pub(in super::super) fn pick_song(index: u64, corner: Option<Corner>) {
   change(|shelf| {
      let track = shelf.tracks().get(index as usize).cloned();
      open(shelf, track, corner);
      None
   });
}

/// For the song that plays.
pub(in super::super) fn pick_playing(song: &Song, corner: Option<Corner>) {
   change(|shelf| {
      open(shelf, Track::playing(song), corner);
      None
   });
}

pub(in super::super) fn close_picker() {
   change(|shelf| {
      shelf.picker = None;
      None
   });
}

/// Checks or unchecks one of your lists, `index` is its position on the left.
pub(in super::super) fn toggle(index: u64) {
   change(|shelf| {
      let list = shelf.lists.ready()?.get(index as usize)?.clone();
      let toggled = &mut shelf.picker.as_mut()?.toggled;
      if let Some(position) = toggled.iter().position(|id| *id == list.id) {
         toggled.remove(position);
      } else {
         toggled.push(list.id);
      }
      None
   });
}

/// "Done" was clicked.
pub(in super::super) fn save() {
   change(|shelf| {
      let picker = shelf.picker.take()?;
      let lists = shelf.lists.ready()?.iter();
      let lists: Vec<_> = lists.filter(|list| picker.toggled.contains(&list.id)).cloned().collect();
      (!lists.is_empty()).then_some(Job::Save {
         track: picker.track,
         lists,
      })
   });
}

/// Makes a playlist with only this song. Its name is what was typed, or the
/// title of the song like in Spotify.
pub(in super::super) fn create_list() {
   change(|shelf| {
      let picker = shelf.picker.take()?;
      let name = match picker.query.trim() {
         "" => picker.track.title.clone(),
         name => name.to_owned(),
      };
      Some(Job::Create {
         name,
         track: picker.track,
      })
   });
}

impl Shelf {
   /// Whether the song will be in this list after "Done". `None` if we don't know
   /// what is in there.
   pub(in super::super) fn is_checked(&self, picker: &Picker, list: &super::List) -> Option<bool> {
      let is_in = self.is_in(list, &picker.track.uri)?;
      Some(is_in != picker.toggled.contains(&list.id))
   }

   /// Lists for the picker with their position on the left. First the ones that
   /// have the song already, then all others.
   pub(in super::super) fn choices(&self, picker: &Picker) -> [Vec<(u64, &super::List)>; 2] {
      let query = picker.query.trim().to_lowercase();
      let lists = self.lists.ready().into_iter().flatten();
      lists
         .zip(0..)
         .map(|(list, index)| (index, list))
         .filter(|(_, list)| self.can_change(list) && list.kind != Kind::Album)
         .filter(|(_, list)| list.name.to_lowercase().contains(&query))
         .partition::<Vec<_>, _>(|(_, list)| self.is_in(list, &picker.track.uri) == Some(true))
         .into()
   }
}
