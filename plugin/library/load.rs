//! Asks Spotify for your lists and the songs in them. Runs on the thread of
//! `worker`.

use super::{
   super::account,
   Job,
   Kind,
   List,
   Load,
   MAX_SONGS,
   Play,
   Release,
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
   let mine = own.profile().ok();
   let me = mine.as_ref().map(|profile| profile.id.clone());
   // Discord's login knows your name too.
   let profile = mine.or_else(|| web.profile().ok());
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
   change(generation, |shelf| {
      if let Some((me, lists)) = me.as_ref().zip(lists.as_ref().ok()) {
         shelf.known.keep(me, lists);
      }
      // Without internet it's still the same account.
      if me.is_some() || !account::is_signed_in() {
         shelf.me = me;
      }
      shelf.profile = profile.or_else(|| shelf.profile.take());
      match lists {
         Ok(lists) => {
            shelf.lists = Load::Ready(lists);
            shelf.notice = notice;
         },
         // The old ones are better than nothing.
         Err(_) if shelf.lists.ready().is_some() => {},
         Err(problem) => shelf.lists = Load::Failed(problem.text().to_owned()),
      }
   });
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

/// Whether nobody has loaded these songs in the meantime.
fn is_missing(list: &List, offset: u64) -> bool {
   let shared = shared();
   let opened = shared.shelf.as_ref().and_then(|shelf| shelf.opened.as_ref());
   opened.is_some_and(|(opened, tracks)| {
      opened == list && tracks.ready().map_or(offset == 0, |tracks| tracks.next == Some(offset))
   })
}

pub(super) fn songs(generation: u64, web: &mut Web, own: &mut Web, list: &List, offset: u64) {
   if !is_missing(list, offset) {
      return;
   }
   let is_mine = {
      let shared = shared();
      let mut shelf = shared.shelf.iter();
      shelf.any(|shelf| shelf.can_change(list) || (matches!(list.kind, Kind::Liked | Kind::Show) && shelf.me.is_some()))
   };
   let loaded = tracks_of(web, own, list, offset, is_mine);
   if let Err(problem) = &loaded {
      log::info!("spotify player: no songs of a {:?}: {problem:?}", list.kind);
   }
   let has_worked = loaded.is_ok();
   change(generation, |shelf| {
      // Something else could have been opened by now.
      let Some((_, tracks)) = shelf.opened.as_mut().filter(|(opened, _)| opened == list) else {
         return;
      };
      match (loaded, &mut *tracks) {
         (Ok(more), Load::Ready(Tracks { items, next, .. })) if *next == Some(offset) => {
            items.extend(more.items);
            *next = more.next;
            if shelf.marked.wants_all {
               shelf.mark_all();
            }
         },
         // It was opened again in the meantime.
         (Ok(_), Load::Ready(_)) => {},
         (Ok(_), _) if offset > 0 => {},
         (Ok(all), _) => *tracks = Load::Ready(all),
         (Err(problem), Load::Ready(_)) => shelf.notice = Some(Notice::new(problem.text())),
         (Err(problem), _) => *tracks = Load::Failed(problem.text().to_owned()),
      }
   });
   let mut shared = shared();
   if has_worked && shared.generation == generation {
      shared.load_rest();
   }
}

/// The liked songs for somebody who wants to hear all of them, without the link for that.
pub(super) fn likes_to_play(web: &mut Web, own: &mut Web, liked: &List, is_shuffled: bool) -> Result<Play, Problem> {
   if is_shuffled {
      let known = shared().shelf.as_ref().map(|shelf| shelf.some_likes(&[])).unwrap_or_default();
      if !known.is_empty() {
         return Ok(Play {
            length: known.len() as u64,
            tracks: known,
            ..Play::default()
         });
      }
   }
   let mut songs = Vec::new();
   let mut next = Some(0);
   while let Some(offset) = next.filter(|_| songs.len() < MAX_SONGS) {
      match tracks_of(web, own, liked, offset, true) {
         Ok(page) => {
            songs.extend(page.items);
            next = page.next;
         },
         // Some of them are better than none.
         Err(_) if !songs.is_empty() => break,
         Err(problem) => return Err(problem),
      }
   }
   Ok(Play::any_of(&songs))
}

/// The next albums of an artist.
pub(super) fn section(generation: u64, web: &mut Web, own: &mut Web, artist: &List, release: Release, offset: u64) {
   let loaded = either(web, own, |web| web.releases_by(artist, release, offset));
   let mut is_done = true;
   change(generation, |shelf| {
      let opened = shelf.opened.as_mut().filter(|(opened, _)| opened == artist);
      let Some((_, Load::Ready(tracks))) = opened else {
         return;
      };
      let section = tracks.sections.iter_mut().find(|section| section.release == release && section.next == Some(offset));
      match (section, loaded) {
         (Some(section), Ok((items, next))) => {
            for item in items {
               if !section.items.contains(&item) {
                  section.items.push(item);
               }
            }
            section.next = next;
            is_done = next.is_none() || !section.is_open;
         },
         (Some(_), Err(problem)) => shelf.notice = Some(Notice::new(problem.text())),
         (None, _) => {},
      }
   });
   if is_done {
      return;
   }
   // Somebody wants to see all of them.
   let mut shared = shared();
   let sections = shared.shelf.as_ref().map(Shelf::sections).unwrap_or_default();
   let next = sections.iter().find(|section| section.release == release).and_then(|section| section.next);
   if let Some(offset) = next.filter(|_| shared.generation == generation) {
      shared.add(Job::LoadSection {
         artist: artist.clone(),
         release,
         offset,
      });
   }
}

/// What the music comes from.
pub(super) fn source(generation: u64, web: &mut Web, own: &mut Web, link: &str) {
   let list = either(own, web, |web| web.list(link));
   if let Err(problem) = &list {
      log::info!("spotify player: could not find out what the music comes from: {problem:?}");
   }
   change(generation, |shelf| shelf.source = Some((link.to_owned(), list.ok())));
}

/// Your albums, artists or podcasts.
pub(super) fn mine(generation: u64, web: &mut Web, own: &mut Web, kind: Kind) {
   let lists = either(own, web, |web| {
      match kind {
         Kind::Album => web.saved_albums(),
         Kind::Show => web.saved_shows(),
         _ => web.followed_artists(),
      }
   });
   if let Err(problem) = &lists {
      log::info!("spotify player: no {kind:?}: {problem:?}");
   }
   change(generation, |shelf| {
      let Some(place) = shelf.mine(kind) else {
         return;
      };
      match lists {
         Ok(lists) => *place = Some(Load::Ready(lists)),
         Err(_) if place.as_ref().is_some_and(|old| old.ready().is_some()) => {},
         Err(problem) => *place = Some(Load::Failed(problem.text().to_owned())),
      }
   });
}

/// Opens the album of the song, or the artist.
pub(super) fn go_to(generation: u64, web: &mut Web, own: &mut Web, track: &Track, kind: Kind, name: &str) {
   match either(web, own, |web| web.origin(track, kind, name)) {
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
