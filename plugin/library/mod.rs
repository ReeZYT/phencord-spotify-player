//! Your playlists and the search, for the big player.
//!
//! - `worker` is the thread that asks Spotify, it only runs while it's needed
//! - `web` talks to Spotify's web API, `answers` reads what comes back
//! - `shelf` is what the big player shows, `music` are the songs and lists in it
//! - `picker` is the window that asks for playlists, `edit` and `change` do what
//!   was chosen there
//! - `load` gets what is shown, `browse` are the requests for albums and artists
//! - `queue` is what plays next, `menu` is the one of a song
//! - `clicks` changes what is shown

mod answers;
mod browse;
#[cfg(test)] mod browse_tests;
#[cfg(test)] mod play_tests;
mod change;
mod clicks;
mod edit;
#[cfg(test)] mod edit_tests;
mod load;
mod menu;
mod music;
mod picker;
mod play;
mod queue;
mod shelf;
mod suggester;
#[cfg(test)] mod tests;
mod web;
mod worker;

use std::{
   collections::VecDeque,
   sync::{
      Condvar,
      Mutex,
      MutexGuard,
      PoisonError,
   },
};

pub(super) use clicks::{
   filter_found,
   filter_own,
   follow,
   load_more,
   load_more_at_end,
   open_found,
   open_own,
   retry,
   search,
   show_side,
};
pub(super) use menu::{
   Choice,
   Menu,
   Target,
   choose,
   close_menu,
   copied,
   like_playing,
   open_menu,
};
pub(super) use music::{
   Found,
   Kind,
   List,
   Load,
   Track,
   Tracks,
};
pub(super) use picker::{
   close_picker,
   create_list,
   pick_playing,
   pick_song,
   save,
   toggle,
};
pub(super) use play::{
   play,
   play_found,
   play_own,
   play_queued,
};
pub(super) use queue::Origin;
pub(super) use shelf::{
   Corner,
   Filter,
   Picker,
   Shelf,
   Side,
};
pub(super) use web::Access;

use super::account;

/// Spotify gives us this many songs at once.
const PAGE: u64 = 50;

/// What the thread has to do.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Job {
   /// The playlists and liked songs.
   LoadLists,
   /// Your albums or artists.
   LoadMine(Kind),
   LoadQueue(queue::Moment),
   LoadTracks { list: List, offset: u64 },
   Search(String),
   Play(Play),
   /// Puts a song that fits to the playlist with this link into the queue.
   Suggest(String),
   /// Opens the album or the artist of the song.
   GoTo { track: Track, kind: Kind },
   /// Plays it after the current song.
   Queue(Track),
   Remove { track: Track, list: List },
   /// Adds the song to these lists, or removes it from the ones that have it.
   Save { track: Track, lists: Vec<List> },
   Create { name: String, track: Track },
}

/// Something that was clicked to be played.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Play {
   /// Link of the playlist or album, so that it goes on with the next song.
   context: Option<String>,
   /// The first one is where it starts. Only this one matters if there is a
   /// `context`, and without any it starts at the beginning.
   tracks:  Vec<String>,
   /// How many songs there are, if it can start with any of them.
   length:  u64,
   /// The position of the first song in the `context`.
   start:   Option<u64>,
}

struct Shared {
   is_open:    bool,
   /// Goes up when the thread has to end.
   generation: u64,
   is_running: bool,
   shelf:      Option<Shelf>,
   /// What the queue on the shelf belongs to.
   queue_for:  Option<queue::Moment>,
   jobs:       VecDeque<Job>,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared {
   is_open:    false,
   generation: 0,
   is_running: false,
   shelf:      None,
   queue_for:  None,
   jobs:       VecDeque::new(),
});
static WAKE_UP: Condvar = Condvar::new();

fn shared() -> MutexGuard<'static, Shared> {
   SHARED.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
   fn add(&mut self, job: Job) {
      self.jobs.push_back(job);
      WAKE_UP.notify_all();
   }

   fn start_thread(&mut self) {
      if !self.is_running {
         // The tests start it themselves.
         self.is_running = cfg!(test) || worker::start(self.generation);
      }
   }

   fn load_lists(&mut self) {
      if !self.jobs.contains(&Job::LoadLists) {
         self.add(Job::LoadLists);
      }
      let shown = self.shelf.as_ref().map(|shelf| shelf.shown);
      if let Some(kind) = shown.and_then(Filter::kind_to_load) {
         self.add(Job::LoadMine(kind));
      }
      self.start_thread();
   }

   /// After a click, so whatever went wrong before isn't interesting anymore.
   fn open_clicked(&mut self, list: List) {
      if let Some(shelf) = &mut self.shelf {
         shelf.notice = None;
      }
      self.open_list(list);
   }

   fn open_list(&mut self, list: List) {
      let Some(shelf) = &mut self.shelf else {
         return;
      };
      shelf.query.clear();
      shelf.opened = Some((list.clone(), Load::Loading));
      self.jobs.retain(|job| !matches!(job, Job::Search(_) | Job::LoadTracks { .. }));
      self.add(Job::LoadTracks { list, offset: 0 });
   }
}

pub(super) fn is_open() -> bool {
   shared().is_open
}

/// Whether the lyrics are in the big player.
pub(super) fn shows_lyrics() -> bool {
   matches!(open_side(), Some(Side::Lyrics | Side::Playing))
}

/// What is open on the right of the big player.
pub(super) fn open_side() -> Option<Side> {
   let shared = shared();
   shared.shelf.as_ref().filter(|_| shared.is_open)?.side
}

/// Opens or closes the big player.
pub(super) fn set_open(is_open: bool) {
   let mut shared = shared();
   shared.is_open = is_open;
   if !is_open {
      return;
   }
   let shelf = shared.shelf.get_or_insert_with(Shelf::empty);
   shelf.notice = None;
   shelf.picker = None;
   shelf.menu = None;
   shared.queue_for = None;
   // New playlists should be there without a restart, so ask every time.
   shared.load_lists();
}

/// Somebody has signed in, so there could be more to see.
pub(super) fn reload() {
   let mut shared = shared();
   if shared.is_open {
      shared.load_lists();
   }
}

/// Lets a song play next that fits to the playlist, but isn't in it.
pub(super) fn suggest(playlist: &str) {
   let mut shared = shared();
   let job = Job::Suggest(playlist.to_owned());
   if !shared.jobs.contains(&job) {
      shared.add(job);
   }
   shared.start_thread();
}

/// Forgets everything, for when the plugin is turned off.
pub(super) fn stop() {
   let mut shared = shared();
   shared.generation += 1;
   shared.is_open = false;
   shared.is_running = false;
   shared.shelf = None;
   shared.queue_for = None;
   shared.jobs.clear();
   WAKE_UP.notify_all();
}

/// What to show, `None` while the big player is closed.
pub(super) fn current() -> Option<Shelf> {
   let shared = shared();
   shared.shelf.clone().filter(|_| shared.is_open)
}

/// The same, but also while it's closed.
pub(super) fn last_shown() -> Option<Shelf> {
   let shelf = shared().shelf.clone()?;
   Some(Shelf {
      account: account::status(),
      ..shelf
   })
}

/// Opens the big player with this in it.
#[cfg(test)]
pub(super) fn show_for_tests(shelf: Shelf) {
   stop();
   let mut shared = shared();
   shared.is_open = true;
   shared.shelf = Some(shelf);
}

#[cfg(test)]
pub(super) fn suggestions_for_tests() -> usize {
   shared().jobs.iter().filter(|job| matches!(job, Job::Suggest(_))).count()
}

/// How often something was told to play.
#[cfg(test)]
pub(super) fn plays_for_tests() -> usize {
   shared().jobs.iter().filter(|job| matches!(job, Job::Play(_))).count()
}

/// How often playlists should be changed.
#[cfg(test)]
pub(super) fn edits_for_tests() -> usize {
   let is_edit = |job: &&Job| matches!(job, Job::Save { .. } | Job::Remove { .. } | Job::Create { .. });
   shared().jobs.iter().filter(is_edit).count()
}
