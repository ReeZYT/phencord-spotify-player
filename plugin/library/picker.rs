//! Clicks in the window that asks which playlists some songs should be in. It opens
//! with the plus next to a song, and nothing changes before "Done".

use super::{
   super::{
      language::say_with,
      state::Song,
   },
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

pub(super) fn open(shelf: &mut Shelf, tracks: Vec<Track>, corner: Option<Corner>) {
   shelf.picker = (shelf.can_add() && !tracks.is_empty()).then(|| {
      Picker {
         tracks,
         query: String::new(),
         toggled: Vec::new(),
         corner,
      }
   });
}

/// For a song that is on the screen, and all others that are marked if it's one of them.
pub(in super::super) fn pick_song(index: u64, corner: Option<Corner>) {
   change(|shelf| {
      let tracks = shelf.tracks_at(&shelf.with_marked(index));
      open(shelf, tracks, corner);
      None
   });
}

/// For the song that plays.
pub(in super::super) fn pick_playing(song: &Song, corner: Option<Corner>) {
   change(|shelf| {
      open(shelf, Track::playing(song).into_iter().collect(), corner);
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
         tracks: picker.tracks,
         lists,
      })
   });
}

/// Makes a playlist with only these songs. Its name is what was typed, or the
/// title of the first one like in Spotify.
pub(in super::super) fn create_list() {
   change(|shelf| {
      let picker = shelf.picker.take()?;
      let name = match picker.query.trim() {
         "" => picker.tracks.first()?.title.clone(),
         name => name.to_owned(),
      };
      Some(Job::Create {
         name,
         tracks: picker.tracks,
      })
   });
}

/// Makes a playlist without any songs and opens it. Like in Spotify it has a number until
/// somebody gives it a name.
pub(in super::super) fn create_empty() {
   change(|shelf| {
      let mine = shelf.lists.ready()?.iter().filter(|list| shelf.can_manage(list)).count();
      shelf.me.is_some().then(|| {
         Job::Create {
            name: say_with("My playlist no. {}", mine + 1),
            tracks: Vec::new(),
         }
      })
   });
}

impl Shelf {
   /// Whether the songs will be in this list after "Done". `None` if we don't know
   /// what is in there.
   pub(in super::super) fn is_checked(&self, picker: &Picker, list: &super::List) -> Option<bool> {
      let is_in = self.has_all(list, &picker.tracks)?;
      Some(is_in != picker.toggled.contains(&list.id))
   }

   /// Whether all of the songs are in there, `None` if we don't know.
   pub(super) fn has_all(&self, list: &super::List, tracks: &[Track]) -> Option<bool> {
      tracks.iter().try_fold(true, |all, track| Some(all && self.is_in(list, &track.uri)?))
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
         .partition::<Vec<_>, _>(|(_, list)| self.has_all(list, &picker.tracks) == Some(true))
         .into()
   }
}
