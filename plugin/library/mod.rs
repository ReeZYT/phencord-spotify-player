//! Your playlists and the search, for the big player.
//!
//! - `worker` is the thread that asks Spotify, it only runs while it's needed
//! - `web` talks to Spotify's web API, `answers` reads what comes back
//! - `shelf` is what the big player shows, `music` are the songs and lists in it
//! - `picker` is the window that asks for playlists, `edit` and `change` do what
//!   was chosen there
//! - `reader` finds out which songs are in your lists, `contents` remembers it, `small` tells the small player
//! - `job` is what the thread can do, `load` gets what is shown, `browse` are the requests for albums and artists
//! - `home` is the start page, `history` are the recent searches, `profile` is you
//! - `devices` is where the music comes out, and moves it
//! - `keep` saves albums and follows artists and podcasts
//! - `queue` is what plays next, `menu` is the one of a song
//! - `radio` has songs that fit to another one
//! - `clicks` changes what is shown, `page` says what that is
//! - `order` sorts the songs of a playlist, `typing` knows which text field is used
//! - `dialog` is the menu of a playlist, `name` changes what it's called
//! - `arrange` moves the songs in a playlist, `mark` marks several of them
//! - `travel` goes back and forward, `own` is the order of your lists on the left
//! - `liked` plays all of your liked songs, `details` changes what a playlist is about

mod answers;
mod arrange;
#[cfg(test)] mod arrange_tests;
mod browse;
#[cfg(test)] mod browse_tests;
#[cfg(test)] mod play_tests;
#[cfg(test)] mod podcast_tests;
mod change;
mod clicks;
mod contents;
mod details;
mod devices;
mod dialog;
mod edit;
mod history;
pub(super) mod home;
#[cfg(test)] mod edit_tests;
mod job;
mod keep;
mod liked;
mod load;
mod mark;
mod menu;
mod music;
mod name;
mod order;
#[cfg(test)] mod order_tests;
mod own;
mod page;
mod picker;
mod play;
mod profile;
mod queue;
mod radio;
#[cfg(test)] mod radio_tests;
#[cfg(test)] mod several_tests;
mod reader;
mod shelf;
mod small;
mod suggester;
#[cfg(test)] mod tests;
mod travel;
mod typing;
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
   time::Instant,
};

pub(super) use clicks::{
   filter_found,
   filter_own,
   follow,
   load_more,
   load_more_at_end,
   open_found,
   open_liked,
   open_own,
   open_section,
   open_songs,
   open_source,
   retry,
   show_side,
};
pub(super) use arrange::{
   drop_on_list,
   drop_songs,
};
pub(super) use details::{
   Details,
   choose_visibility,
   paint,
   save_details,
};
pub(super) use devices::{
   Device,
   DeviceKind,
   Devices,
   choose_device,
   close_devices,
   is_choosing_device,
   open_devices,
};
pub(super) use dialog::{
   Dialog,
   ListChoice,
   ListTarget,
   Step,
   ask,
   change_details,
   choose_for_list,
   close_dialog,
   confirm,
   open_dialog,
};
pub(super) use keep::toggle_kept;
pub(super) use mark::{
   mark,
   mark_all,
   unmark,
};
pub(super) use menu::{
   Choice,
   Menu,
   Target,
   choose,
   close_menu,
   copied,
   go_to_artist_of_opened,
   go_to_playing,
   go_to_queued,
   go_to_shown,
   like_playing,
   open_menu,
};
pub(super) use music::{
   Episode,
   Found,
   Item,
   Kind,
   List,
   Load,
   Release,
   Section,
   Track,
   Tracks,
};
pub(super) use order::{
   SortBy,
   sort_by,
   sort_column,
};
pub(super) use own::{
   OwnSort,
   sort_own,
};
pub(super) use name::{
   change_name,
   forget_name,
   save_name,
};
pub(super) use page::{
   BEST_RESULT,
   Filter,
   Page,
   Side,
   covers_lists,
   forget,
   go_home,
   is_searched,
   leave_recent,
   notify,
   place,
   show_all,
   show_lyrics,
   show_profile,
};
pub(super) use picker::{
   close_picker,
   create_empty,
   create_list,
   pick_playing,
   pick_song,
   save,
   toggle,
};
pub(super) use play::{
   open_item,
   play,
   play_along,
   play_found,
   play_item,
   play_link,
   play_own,
   play_queued,
};
pub(super) use queue::Origin;
pub(crate) use shelf::Corner;
pub(super) use shelf::{
   Picker,
   Shelf,
};
pub(super) use small::{
   Saved,
   is_picking,
   keep_up,
   saved,
};
pub(super) use travel::{
   remember_spot,
   travel,
};
pub(super) use typing::{
   Field,
   search,
   show_recent,
   type_in,
};
#[cfg(test)] pub(super) use profile::Profile;
pub(super) use web::Access;

use job::{
   Job,
   Play,
};
use order::Order;

use super::{
   account,
   worker as player,
};

/// Spotify gives us this many songs at once.
const PAGE: u64 = 50;
/// That many songs can be played without a link for all of them. More would be a very long
/// request, and nobody hears the end of these either.
const MAX_SONGS: usize = 300;

struct Shared {
   is_open:    bool,
   /// Goes up when the thread has to end.
   generation: u64,
   is_running: bool,
   shelf:      Option<Shelf>,
   /// What the queue on the shelf belongs to.
   queue_for:  Option<queue::Moment>,
   /// When your lists were loaded for the last time.
   asked_at:   Option<Instant>,
   jobs:       VecDeque<Job>,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared {
   is_open:    false,
   generation: 0,
   is_running: false,
   shelf:      None,
   queue_for:  None,
   asked_at:   None,
   jobs:       VecDeque::new(),
});
static WAKE_UP: Condvar = Condvar::new();

fn shared() -> MutexGuard<'static, Shared> {
   SHARED.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
   fn add(&mut self, job: Job) {
      if let (Job::Play(play), Some(shelf)) = (&job, &mut self.shelf) {
         shelf.played_from = play.liked.as_ref().map(|liked| liked.list.id.clone());
      }
      self.jobs.push_back(job);
      WAKE_UP.notify_all();
   }

   /// For songs of this list, if Spotify doesn't get the link of the list itself.
   fn play_songs_of(&mut self, list: &List, play: Play) {
      self.add(Job::Play(play));
      if let Some(shelf) = &mut self.shelf {
         shelf.played_from = Some(list.id.clone());
      }
   }

   fn start_thread(&mut self) {
      if !self.is_running {
         // The tests start it themselves.
         self.is_running = cfg!(test) || worker::start(self.generation);
      }
   }

   fn shelf_or_new(&mut self) -> &mut Shelf {
      self.shelf.get_or_insert_with(|| {
         Shelf {
            history: history::load(),
            known: contents::load(),
            ..Shelf::empty()
         }
      })
   }

   fn load_lists(&mut self) {
      self.asked_at = Some(Instant::now());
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
         shelf.remember_spot();
         let finished = shelf.finish_search();
         shelf.leave();
         self.jobs.extend(finished);
      }
      self.open_list(list);
   }

   fn open_list(&mut self, list: List) {
      let Some(shelf) = &mut self.shelf else {
         return;
      };
      shelf.query.clear();
      shelf.order = Order::default();
      shelf.shows_all_songs = false;
      shelf.marked.clear();
      shelf.opened = Some((list.clone(), Load::Loading));
      self.jobs.retain(|job| !matches!(job, Job::Search(_) | Job::SearchMore { .. } | Job::LoadTracks { .. }));
      self.load_songs(list);
   }

   /// For a list that is open already.
   fn load_songs(&mut self, list: List) {
      self.jobs.retain(|job| !matches!(job, Job::CheckKept(_)));
      let can_keep = self.shelf.as_ref().is_some_and(|shelf| shelf.can_keep(&list));
      self.add(Job::LoadTracks {
         list: list.clone(),
         offset: 0,
      });
      if can_keep {
         self.add(Job::CheckKept(list));
      }
   }
}

pub(super) fn is_open() -> bool {
   shared().is_open
}

/// Whether the lyrics are in the big player.
pub(super) fn shows_lyrics() -> bool {
   matches!(open_side(), Some(Side::Lyrics | Side::Playing)) || {
      let shared = shared();
      shared.is_open && shared.shelf.as_ref().is_some_and(|shelf| shelf.page() == Page::Lyrics)
   }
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
   if let Some(shelf) = &mut shared.shelf {
      shelf.devices = None;
   }
   if !is_open {
      let finished = shared.shelf.as_mut().and_then(Shelf::finish_search);
      finished.into_iter().for_each(|job| shared.add(job));
      return;
   }
   let shelf = shared.shelf_or_new();
   shelf.notice = None;
   shelf.on_top = None;
   shelf.is_recent_open = false;
   // Try the ones again that didn't work.
   shelf.covers.retain(|_, file| file.is_some());
   shelf.home.load_if_old();
   shelf.picker = None;
   shelf.menu = None;
   shelf.dialog = None;
   shelf.new_name = None;
   shelf.own_query.clear();
   shelf.marked.clear();
   shared.queue_for = None;
   // New playlists should be there without a restart, so ask every time.
   shared.load_lists();
}

/// Somebody has signed in or out, so there could be more or less to see.
pub(super) fn reload() {
   let mut shared = shared();
   if let Some(shelf) = &mut shared.shelf {
      shelf.home.load_again();
   }
   shared.asked_at = None;
   if shared.is_open {
      shared.load_lists();
   }
}

/// Nothing about the playlists stays on this PC.
pub(super) fn signed_out() {
   if let Some(shelf) = &mut shared().shelf {
      shelf.me = None;
      shelf.known = contents::Known::default();
   }
   contents::delete();
   reload();
}

/// Something else is on the screen now. The thread sleeps while there is nothing to do,
/// and it has to look whether there are new covers to load.
pub(super) fn wake_up() {
   WAKE_UP.notify_all();
}

/// One of your friends plays something else, that can have a new cover.
pub(super) fn friends_changed() {
   if open_side() == Some(Side::Friends) {
      wake_up();
      player::redraw(true);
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
   shared.asked_at = None;
   shared.jobs.clear();
   WAKE_UP.notify_all();
}

/// What to show, `None` while the big player is closed.
pub(super) fn current() -> Option<Shelf> {
   let shared = shared();
   shared.shelf.clone().filter(|_| shared.is_open)
}

/// Who the song is by, if it's in one of the lists that were loaded.
pub(super) fn artist_of(song: &super::state::Song) -> Option<String> {
   shared().shelf.as_ref()?.artist_of(song)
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

/// The first song that was told to play last.
#[cfg(test)]
pub(super) fn last_play_for_tests() -> Option<String> {
   let play = |job: &Job| if let Job::Play(play) = job { play.tracks.first().cloned() } else { None };
   shared().jobs.iter().rev().find_map(play)
}

/// How often playlists should be changed.
#[cfg(test)]
pub(super) fn edits_for_tests() -> usize {
   let is_edit = |job: &&Job| {
      matches!(
         job,
         Job::Save { .. }
            | Job::Add { .. }
            | Job::Remove { .. }
            | Job::Create { .. }
            | Job::Move { .. }
            | Job::Rename { .. }
            | Job::Describe { .. }
            | Job::Keep { .. }
            | Job::Delete(_)
      )
   };
   shared().jobs.iter().filter(is_edit).count()
}
