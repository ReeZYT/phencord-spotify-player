//! The menu of a song, it opens with the three dots or a right click.

use super::{
   super::{
      account,
      state::Song,
   },
   Item,
   Job,
   Kind,
   List,
   Load,
   Shelf,
   Track,
   picker,
   shared,
   shelf::{
      Corner,
      Notice,
   },
};

#[derive(Clone, Debug)]
pub(in super::super) struct Menu {
   /// At least one. It can be all the marked ones.
   pub(in super::super) tracks: Vec<Track>,
   pub(in super::super) corner: Option<Corner>,
   /// The list that it's in, if it can be removed from there.
   pub(super) list:             Option<List>,
   /// Where it is in there, if it can be moved.
   place:                       Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Choice {
   Like,
   Pick,
   Remove,
   /// To the start of the playlist.
   Top,
   End,
   Queue,
   Radio,
   Artist,
   Album,
   Copy,
}

impl Choice {
   pub(in super::super) const ALL: [Self; 10] = [
      Self::Pick,
      Self::Like,
      Self::Remove,
      Self::Top,
      Self::End,
      Self::Queue,
      Self::Radio,
      Self::Artist,
      Self::Album,
      Self::Copy,
   ];
}

/// What was clicked.
#[derive(Clone, Copy, Debug)]
pub(in super::super) enum Target<'a> {
   /// Position of a song in the middle.
   Shown(u64),
   /// On the home page or in the recent searches, see [`super::place`].
   Item(u64),
   /// Position in the queue.
   Queued(u64),
   Playing(&'a Song),
}

/// `corner` gets how many choices there are.
pub(in super::super) fn open_menu(target: Target<'_>, corner: impl FnOnce(usize) -> Option<Corner>) {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return;
   };
   let tracks = match target {
      Target::Shown(index) => {
         // Spotify marks the song too, so it's clear what the menu is for.
         if !shelf.marked.has(index) {
            shelf.marked.only(index);
         }
         shelf.tracks_at(&shelf.with_marked(index))
      },
      Target::Item(place) => {
         match shelf.item(place) {
            Some(Item::Song(track)) => vec![track.clone()],
            _ => Vec::new(),
         }
      },
      Target::Queued(index) => shelf.queued(index).cloned().into_iter().collect(),
      Target::Playing(song) => Track::playing(song).into_iter().collect(),
   };
   let is_in_list = matches!(target, Target::Shown(_)) && !shelf.is_searching();
   let list = shelf.opened.as_ref().map(|(list, _)| list).filter(|_| is_in_list);
   let list = list.filter(|list| list.kind == Kind::Playlist && shelf.can_change(list)).cloned();
   let place = if let Target::Shown(index) = target { shelf.place_of(index).filter(|_| tracks.len() == 1) } else { None };
   let menu = (!tracks.is_empty()).then_some(Menu {
      tracks,
      corner: None,
      list,
      place,
   });
   shelf.menu = menu.map(|menu| {
      Menu {
         corner: corner(Choice::ALL.into_iter().filter(|&choice| shelf.has_choice(&menu, choice)).count()),
         ..menu
      }
   });
}

pub(in super::super) fn close_menu() {
   if let Some(shelf) = &mut shared().shelf {
      shelf.menu = None;
   }
}

/// Does what was clicked in the menu. Returns the link that should be copied.
pub(in super::super) fn choose(choice: Choice) -> Option<String> {
   let mut shared = shared();
   let shelf = shared.shelf.as_mut()?;
   let menu = shelf.menu.take()?;
   if shelf.why_not(&menu, choice).is_some() {
      return None;
   }
   let tracks = menu.tracks;
   let track = tracks.first()?.clone();
   let job = match choice {
      Choice::Pick => {
         picker::open(shelf, tracks, menu.corner);
         return None;
      },
      Choice::Copy => return web_link(&track.uri),
      Choice::Like => like(shelf, tracks)?,
      Choice::Remove => {
         Job::Remove {
            tracks,
            list: menu.list?,
         }
      },
      Choice::Top => shelf.arrange(menu.place?, Some(0))?,
      Choice::End => shelf.arrange(menu.place?, None)?,
      Choice::Queue => Job::Queue(tracks),
      Choice::Radio => {
         shared.open_radio(track);
         return None;
      },
      Choice::Artist => go_to(track, Kind::Artist, 0),
      Choice::Album => go_to(track, Kind::Album, 0),
   };
   shared.add(job);
   None
}

/// `artist` says which one it is, if the song is by several.
fn go_to(track: Track, kind: Kind, artist: usize) -> Job {
   Job::GoTo {
      name: track.artist.split(", ").nth(artist).unwrap_or_default().to_owned(),
      track,
      kind,
   }
}

/// The name of an artist or album was clicked, next to the song at this position in the
/// middle. For `artist` see [`go_to`].
pub(in super::super) fn go_to_shown(index: u64, kind: Kind, artist: usize) {
   let mut shared = shared();
   let track = shared.shelf.as_ref().and_then(|shelf| shelf.tracks().get(index as usize)).cloned();
   if let Some(track) = track {
      shared.add(go_to(track, kind, artist));
   }
}

/// One of the artists of the opened album.
pub(in super::super) fn go_to_artist_of_opened(artist: usize) {
   let mut shared = shared();
   let job = shared.shelf.as_ref().and_then(|shelf| {
      let (list, _) = shelf.opened.as_ref()?;
      let name = list.by.split(", ").nth(artist)?.to_owned();
      let has_name = |track: &&Track| track.artist.split(", ").any(|other| other == name);
      let track = shelf.tracks().iter().find(has_name).or_else(|| shelf.tracks().first())?.clone();
      Some(Job::GoTo {
         track,
         kind: Kind::Artist,
         name,
      })
   });
   if let Some(job) = job {
      shared.add(job);
   }
}

/// The same in the queue.
pub(in super::super) fn go_to_queued(index: u64, artist: usize) {
   let mut shared = shared();
   let track = shared.shelf.as_ref().and_then(|shelf| shelf.queued(index)).cloned();
   if let Some(track) = track {
      shared.add(go_to(track, Kind::Artist, artist));
   }
}

/// And for the song that plays.
pub(in super::super) fn go_to_playing(song: &Song, kind: Kind, artist: usize) {
   if let Some(track) = Track::playing(song) {
      shared().add(go_to(track, kind, artist));
   }
}

/// The heart: adds the song to the liked ones, or removes it from there.
pub(in super::super) fn like_playing(song: &Song) {
   let mut shared = shared();
   let track = Track::playing(song);
   let job = shared.shelf.as_ref().zip(track).and_then(|(shelf, track)| like(shelf, vec![track]));
   if let Some(job) = job {
      shared.add(job);
   }
}

fn like(shelf: &Shelf, tracks: Vec<Track>) -> Option<Job> {
   shelf.are_liked(&tracks)?;
   Some(Job::Save {
      tracks,
      lists: vec![shelf.liked_songs()?.clone()],
   })
}

/// Says that the link was copied, or that it wasn't.
pub(in super::super) fn copied(has_worked: bool) {
   if let Some(shelf) = &mut shared().shelf {
      let text = if has_worked { "Link copied" } else { "Couldn't copy the link" };
      shelf.notice = Some(Notice::new(text));
   }
}

/// `spotify:track:1` is `https://open.spotify.com/track/1` for everyone else.
pub(super) fn web_link(uri: &str) -> Option<String> {
   let (kind, id) = uri.strip_prefix("spotify:")?.split_once(':')?;
   Some(format!("https://open.spotify.com/{kind}/{id}"))
}

impl Shelf {
   /// A song in the queue, or one that was played.
   pub(in super::super) fn queued(&self, index: u64) -> Option<&Track> {
      self.queue.ready()?.tracks().nth(index as usize)
   }

   pub(super) fn liked_songs(&self) -> Option<&List> {
      let Load::Ready(lists) = &self.lists else {
         return None;
      };
      lists.iter().find(|list| list.kind == Kind::Liked)
   }

   /// `None` if we can't know or haven't read them yet.
   pub(in super::super) fn is_liked(&self, link: &str) -> Option<bool> {
      self.me.as_ref()?;
      self.is_in(self.liked_songs()?, link)
   }

   /// Whether you like all of them.
   pub(in super::super) fn are_liked(&self, tracks: &[Track]) -> Option<bool> {
      self.me.as_ref()?;
      self.has_all(self.liked_songs()?, tracks)
   }

   /// Whether the choice is in this menu at all.
   pub(in super::super) fn has_choice(&self, menu: &Menu, choice: Choice) -> bool {
      match choice {
         Choice::Remove => menu.list.is_some(),
         Choice::Top => menu.place.is_some_and(|place| place > 0),
         Choice::End => menu.place.is_some(),
         Choice::Radio | Choice::Artist | Choice::Album | Choice::Copy => menu.tracks.len() == 1,
         _ => true,
      }
   }

   /// Why a choice doesn't work right now, `None` if it does.
   pub(in super::super) fn why_not(&self, menu: &Menu, choice: Choice) -> Option<&'static str> {
      let is_podcast = menu.tracks.iter().any(|track| !track.uri.starts_with("spotify:track:"));
      match choice {
         Choice::Pick | Choice::Like if !self.can_add() => {
            Some(match self.account {
               account::Status::Off => "Needs a client ID, see README",
               _ => "Sign in on the left first",
            })
         },
         Choice::Like | Choice::Radio | Choice::Artist | Choice::Album if is_podcast => Some("Only for songs"),
         Choice::Like if self.are_liked(&menu.tracks).is_none() => Some("Still reading your songs"),
         _ => None,
      }
   }
}
