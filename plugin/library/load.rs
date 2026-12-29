//! Asks Spotify for your lists and the songs in them. Runs on the thread of
//! `worker`.

use super::{
   Kind,
   List,
   Load,
   Shelf,
   Track,
   Tracks,
   shared,
   shelf::Notice,
   web::{
      Problem,
      Web,
   },
   worker::{
      change,
      either,
   },
};

const ONLY_PUBLIC: &str = "Spotify only shows Discord the playlists on your profile";

/// Your playlists and the liked songs.
pub(super) fn playlists(generation: u64, web: &mut Web, own: &mut Web) {
   let mut notice = None;
   let me = own.my_id().ok();
   // Our own login also sees the private ones.
   let playlists = me.as_ref().and_then(|_| own.playlists().ok()).map_or_else(|| web.playlists(), Ok);
   let playlists = match playlists {
      Err(Problem::NotAllowed) => {
         log::info!("spotify player: Discord may not read all playlists, trying the public ones");
         notice = Some(Notice::new(ONLY_PUBLIC));
         web.public_playlists()
      },
      playlists => playlists,
   };
   let mut liked = List::new(Kind::Liked, "", "Liked Songs");
   let liked_songs = tracks_of(web, own, &liked, 0, me.is_some());
   let can_read_liked = liked_songs.is_ok();
   if let Ok(songs) = liked_songs {
      liked.count = songs.total;
      // Spotify has no version for them. New songs are at the top.
      let first = songs.items.first().map_or("", |track| &track.uri);
      liked.version = format!("{:?} {first}", songs.total);
   }
   match &playlists {
      Ok(lists) => {
         log::info!(
            "spotify player: {} playlists, liked songs: {can_read_liked}",
            lists.len()
         );
      },
      Err(problem) => log::info!("spotify player: no playlists: {problem:?}"),
   }
   let lists = playlists.map(|playlists| {
      let liked = can_read_liked.then_some(liked);
      liked.into_iter().chain(playlists).collect::<Vec<_>>()
   });
   let mut first = None;
   change(generation, |shelf| {
      shelf.me = me;
      match lists {
         Ok(lists) => {
            first = lists.first().cloned().filter(|_| shelf.opened.is_none());
            shelf.lists = Load::Ready(lists);
            shelf.notice = notice;
         },
         // The old ones are better than nothing.
         Err(_) if shelf.lists.ready().is_some() => {},
         Err(problem) => shelf.lists = Load::Failed(problem.text().to_owned()),
      }
   });
   let mut shared = shared();
   let is_searching = shared.shelf.as_ref().is_some_and(Shelf::is_searching);
   if let Some(first) = first.filter(|_| shared.generation == generation && !is_searching) {
      shared.open_list(first);
   }
}

fn tracks_of(
   web: &mut Web,
   own: &mut Web,
   list: &List,
   offset: u64,
   own_first: bool,
) -> Result<Tracks, Problem> {
   let (first, second) = if own_first { (own, web) } else { (web, own) };
   either(first, second, |web| web.tracks(list, offset))
}

pub(super) fn songs(generation: u64, web: &mut Web, own: &mut Web, list: &List, offset: u64) {
   let is_mine = {
      let shared = shared();
      let mut shelf = shared.shelf.iter();
      shelf.any(|shelf| shelf.can_change(list) || (list.kind == Kind::Liked && shelf.me.is_some()))
   };
   let loaded = tracks_of(web, own, list, offset, is_mine);
   if let Err(problem) = &loaded {
      log::info!("spotify player: no songs of a {:?}: {problem:?}", list.kind);
   }
   change(generation, |shelf| {
      // Something else could have been opened by now.
      let Some((_, tracks)) = shelf.opened.as_mut().filter(|(opened, _)| opened == list) else {
         return;
      };
      match (loaded, &mut *tracks) {
         (Ok(more), Load::Ready(Tracks { items, next, .. })) if *next == Some(offset) => {
            items.extend(more.items);
            *next = more.next;
         },
         (Ok(all), _) => *tracks = Load::Ready(all),
         (Err(problem), Load::Ready(_)) => shelf.notice = Some(Notice::new(problem.text())),
         (Err(problem), _) => *tracks = Load::Failed(problem.text().to_owned()),
      }
   });
}

/// Your albums or artists.
pub(super) fn mine(generation: u64, web: &mut Web, own: &mut Web, kind: Kind) {
   let lists = either(own, web, |web| {
      if kind == Kind::Album { web.saved_albums() } else { web.followed_artists() }
   });
   if let Err(problem) = &lists {
      log::info!("spotify player: no {kind:?}: {problem:?}");
   }
   change(generation, |shelf| {
      let place = if kind == Kind::Album { &mut shelf.albums } else { &mut shelf.artists };
      match lists {
         Ok(lists) => *place = Some(Load::Ready(lists)),
         Err(_) if place.as_ref().is_some_and(|old| old.ready().is_some()) => {},
         Err(problem) => *place = Some(Load::Failed(problem.text().to_owned())),
      }
   });
}

/// Opens the album of the song, or the artist.
pub(super) fn go_to(generation: u64, web: &mut Web, own: &mut Web, track: &Track, kind: Kind) {
   match either(web, own, |web| web.origin(track, kind)) {
      Ok(list) => {
         let mut shared = shared();
         if shared.generation == generation {
            shared.open_clicked(list);
         }
      },
      Err(problem) => {
         log::info!("spotify player: could not find the {kind:?} of a song: {problem:?}");
         change(generation, |shelf| shelf.notice = Some(Notice::new(problem.text())));
      },
   }
}
