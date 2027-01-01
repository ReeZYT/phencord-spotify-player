//! What is in the middle of the big player, on its right side, and the filters.

use super::{
   super::state::Song,
   Item,
   Job,
   Kind,
   List,
   Shelf,
   home,
   shared,
   shelf::Notice,
};

/// What is shown in the middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Page {
   Home,
   /// A playlist, album or artist.
   Opened,
   /// What the search has found.
   Found,
   Profile,
   /// The lyrics of the song that plays, as large as possible.
   Lyrics,
}

/// Which lists to show, on the left or of the search results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Filter {
   All,
   Songs,
   Playlists,
   Albums,
   Artists,
   Podcasts,
}

impl Filter {
   /// In the order of their buttons.
   pub(in super::super) const OWN: [Self; 4] = [Self::Playlists, Self::Albums, Self::Artists, Self::Podcasts];
   pub(in super::super) const FOUND: [Self; 6] =
      [Self::All, Self::Songs, Self::Artists, Self::Albums, Self::Playlists, Self::Podcasts];

   /// Those are only loaded when somebody wants to see them.
   pub(super) const fn kind_to_load(self) -> Option<Kind> {
      match self {
         Self::Albums => Some(Kind::Album),
         Self::Artists => Some(Kind::Artist),
         Self::Podcasts => Some(Kind::Show),
         _ => None,
      }
   }

   pub(in super::super) fn has(self, kind: Kind) -> bool {
      match self {
         Self::All => true,
         Self::Songs => false,
         Self::Playlists => matches!(kind, Kind::Playlist | Kind::Liked),
         Self::Albums => kind == Kind::Album,
         Self::Artists => kind == Kind::Artist,
         Self::Podcasts => kind == Kind::Show,
      }
   }
}

/// What is shown on the right side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Side {
   Playing,
   Lyrics,
   Queue,
   Friends,
   Info,
}

impl Side {
   /// In the order of their buttons.
   pub(in super::super) const ALL: [Self; 5] =
      [Self::Playing, Self::Lyrics, Self::Queue, Self::Friends, Self::Info];
}

/// Songs and lists on the home page and in the recent searches have one number for
/// the row they are in and their position in it. Row 0 are the searches.
const IN_ROW: u64 = 1_000;

/// The row of the best result of a search.
const BEST: u64 = 900;
pub(in super::super) const BEST_RESULT: u64 = BEST * IN_ROW;

/// Whether it's one of the searches.
pub(in super::super) const fn is_searched(place: u64) -> bool {
   place < IN_ROW
}

pub(in super::super) const fn place(row: usize, position: usize) -> u64 {
   row as u64 * IN_ROW + position as u64
}

impl Shelf {
   pub(in super::super) fn page(&self) -> Page {
      match self.on_top {
         _ if self.is_searching() => Page::Found,
         Some(page) => page,
         _ if self.opened.is_some() => Page::Opened,
         _ => Page::Home,
      }
   }

   /// The recent searches are only there while the search field is empty.
   pub(in super::super) fn shows_recent(&self) -> bool {
      self.is_recent_open && !self.is_searching()
   }

   /// Whether the music comes from this list, also if it's paused.
   pub(in super::super) fn is_source(&self, list: &List, song: &Song) -> bool {
      match &song.context {
         Some(link) if list.kind == Kind::Liked => link.ends_with(":collection"),
         Some(link) => list.uri().as_ref() == Some(link),
         // Spotify doesn't say it if we have only told it the songs.
         None => {
            self.played_from.as_ref() == Some(&list.id)
               && song.link.as_ref().is_some_and(|link| self.is_in(list, link) != Some(false))
         },
      }
   }

   /// The same for anything else.
   pub(in super::super) fn comes_from(&self, item: &Item, song: &Song) -> bool {
      match item {
         Item::Song(track) => track.likeness(song) >= Some(2),
         Item::List(list) => self.is_source(list, song),
         Item::Search(_) => false,
      }
   }

   /// See [`place`].
   pub(in super::super) fn item(&self, place: u64) -> Option<&Item> {
      let position = (place % IN_ROW) as usize;
      if place == BEST_RESULT {
         return self.found.ready().filter(|_| self.is_searching())?.best.as_ref();
      }
      match ((place / IN_ROW) as usize).checked_sub(1) {
         None => self.history.get(position),
         Some(row) => self.home.items(*home::Part::ALL.get(row)?).get(position),
      }
   }

   /// Leaves the search and what is on top, so that something else can be seen.
   pub(super) fn leave(&mut self) {
      self.query.clear();
      self.on_top = None;
      self.is_recent_open = false;
      self.notice = None;
      self.marked.clear();
   }
}

pub(in super::super) fn go_home() {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return;
   };
   shelf.leave();
   shelf.opened = None;
   shelf.expanded = None;
   shared.jobs.retain(|job| !matches!(job, Job::Search(_) | Job::LoadTracks { .. }));
}

pub(in super::super) fn show_profile() {
   if let Some(shelf) = &mut shared().shelf {
      let is_there = shelf.page() == Page::Profile;
      shelf.leave();
      shelf.on_top = (!is_there).then_some(Page::Profile);
   }
}

/// Shows the lyrics in the middle, or what was there before.
pub(in super::super) fn show_lyrics() {
   if let Some(shelf) = &mut shared().shelf {
      let is_there = shelf.page() == Page::Lyrics;
      if !is_there {
         shelf.remember_spot();
      }
      shelf.leave();
      shelf.on_top = (!is_there).then_some(Page::Lyrics);
      if !is_there && shelf.side == Some(Side::Lyrics) {
         // They would be there twice.
         shelf.side = None;
      }
   }
}

/// Returns `false` if the recent searches weren't there.
pub(in super::super) fn leave_recent() -> bool {
   let mut shared = shared();
   let shelf = shared.shelf.as_mut().filter(|shelf| shelf.shows_recent());
   shelf.is_some_and(|shelf| std::mem::take(&mut shelf.is_recent_open))
}

/// Whether the recent searches lie over the lists right now.
pub(in super::super) fn covers_lists() -> bool {
   let shared = shared();
   shared.is_open && shared.shelf.as_ref().is_some_and(Shelf::shows_recent)
}

/// Shows everything in this part of the home page, or only the first ones again.
pub(in super::super) fn show_all(part: u64) {
   if let Some(shelf) = &mut shared().shelf {
      let part = home::Part::ALL.get(part as usize).copied();
      shelf.expanded = part.filter(|_| shelf.expanded != part);
   }
}

/// Removes one of the recent searches, or all of them with `None`.
pub(in super::super) fn forget(position: Option<u64>) {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return;
   };
   match position.map(|position| position as usize) {
      Some(position) if position < shelf.history.len() => {
         shelf.history.remove(position);
      },
      Some(_) => return,
      None => shelf.history.clear(),
   }
   shared.add(Job::SaveHistory);
}

/// Says this for a moment.
pub(in super::super) fn notify(text: impl Into<String>) {
   let mut shared = shared();
   if let Some(shelf) = &mut shared.shelf {
      shelf.notice = Some(Notice::new(text));
      // The thread takes it away again.
      super::WAKE_UP.notify_all();
   }
}
