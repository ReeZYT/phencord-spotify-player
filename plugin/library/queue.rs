//! What plays next and what has played, for the side of the big player.

use super::{
   super::{
      soloist,
      state::Song,
   },
   Load,
   Track,
   shared,
   web::{
      Problem,
      Web,
   },
   worker::{
      change,
      either,
   },
};

/// Spotify tells us about this many songs in one answer.
const AT_ONCE: usize = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Origin {
   /// Somebody put it there.
   Queue,
   /// The playlist or album goes on with it.
   List,
   /// Spotify thinks that it fits.
   Autoplay,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Queue {
   pub(in super::super) upcoming: Vec<(Origin, Track)>,
   /// The newest one first.
   pub(in super::super) recent:   Vec<Track>,
}

impl Queue {
   /// First the upcoming ones, then the recent ones.
   pub(in super::super) fn tracks(&self) -> impl Iterator<Item = &Track> {
      self.upcoming.iter().map(|(_, track)| track).chain(&self.recent)
   }
}

/// For which song the queue was loaded. It's outdated if this is another one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Moment {
   pub(super) song: Option<String>,
   pub(super) live: Option<soloist::Queue>,
}

impl Moment {
   pub(super) fn now(song: Option<String>) -> Self {
      Self {
         song,
         live: soloist::playing_here().map(|live| live.queue),
      }
   }
}

/// Our own player knows best what is next, otherwise Spotify has to be asked.
pub(super) fn load(generation: u64, web: &mut Web, own: &mut Web, moment: &Moment) {
   let mut recent = either(own, web, Web::recent);
   let upcoming = match &moment.live {
      Some(live) => {
         // Better than nothing.
         let previous = || live.previous.iter().rev().filter_map(track).collect();
         recent = recent.or_else(|_| Ok(previous()));
         let next = live.upcoming.iter().filter_map(|next| Some((origin(&next.source), track(next)?)));
         let mut next: Vec<_> = next.collect();
         let played = recent.iter_mut().flatten();
         add_artists(web, own, next.iter_mut().map(|(_, track)| track).chain(played));
         Ok(next)
      },
      None => {
         either(web, own, Web::upcoming)
            .map(|songs| songs.into_iter().map(|song| (Origin::List, song)).collect())
      },
   };
   if let Err(problem) = &recent {
      log::info!("spotify player: could not ask what was played: {problem:?}");
   }
   change(generation, |shelf| {
      shelf.queue = match (upcoming, recent) {
         (Err(problem), Err(_)) => Load::Failed(problem.text().to_owned()),
         (upcoming, recent) => {
            Load::Ready(Queue {
               upcoming: upcoming.unwrap_or_default(),
               recent:   recent.unwrap_or_default(),
            })
         },
      };
   });
}

/// Our own player often only says what a song is called.
fn add_artists<'a>(web: &mut Web, own: &mut Web, tracks: impl Iterator<Item = &'a mut Track>) {
   let mut nameless: Vec<_> = tracks.filter(|track| track.artist.is_empty()).collect();
   if let Some(shelf) = &shared().shelf {
      for track in &mut nameless {
         let song = Song {
            title: track.title.clone(),
            album: track.album.clone(),
            link: Some(track.uri.clone()),
            ..Song::default()
         };
         track.artist = shelf.artist_of(&song).unwrap_or_default();
      }
   }
   nameless.retain(|track| track.artist.is_empty());
   nameless.truncate(AT_ONCE);
   if nameless.is_empty() {
      return;
   }
   let ids: Vec<&str> = nameless.iter().filter_map(|track| track.uri.rsplit(':').next()).collect();
   let ids = ids.join(",");
   match either(web, own, |web| web.artists(&ids)) {
      Ok(artists) => nameless.into_iter().zip(artists).for_each(|(track, artist)| track.artist = artist),
      Err(problem) => log::info!("spotify player: could not ask who the next songs are by: {problem:?}"),
   }
}

fn track(queued: &soloist::Queued) -> Option<Track> {
   Some(Track {
      cover_url: queued.cover_url.clone(),
      ..Track::playing(&queued.song)?
   })
}

fn origin(source: &str) -> Origin {
   match source {
      "queue" => Origin::Queue,
      "autoplay" => Origin::Autoplay,
      _ => Origin::List,
   }
}

impl Web {
   fn upcoming(&mut self) -> Result<Vec<Track>, Problem> {
      Ok(super::answers::upcoming(&self.get("/me/player/queue", &[])?))
   }

   /// In the order of the ids, empty for songs that don't exist.
   fn artists(&mut self, ids: &str) -> Result<Vec<String>, Problem> {
      Ok(super::answers::artists_of_tracks(&self.get("/tracks", &[("ids", ids)])?))
   }

   fn recent(&mut self) -> Result<Vec<Track>, Problem> {
      let answer = self.get("/me/player/recently-played", &[("limit", "20")])?;
      Ok(super::answers::recent(&answer))
   }
}

#[cfg(test)]
mod tests {
   use serde_json::{
      Value,
      json,
   };

   use super::{
      super::{
         super::tests::lock,
         Load,
         Shelf,
         show_for_tests,
         stop,
         tests::server,
      },
      *,
   };

   fn respond(request: &str) -> (u16, Value) {
      match request {
         "GET /tracks?ids=new%2Cgone" => {
            let new = json!({ "name": "new", "artists": [{ "name": "Dido" }, { "name": "Sido" }] });
            (200, json!({ "tracks": [new, null] }))
         },
         _ => (404, Value::Null),
      }
   }

   #[test]
   fn finds_out_who_the_next_songs_are_by() {
      let _lock = lock();
      let by = |title: &str, artist: &str| {
         Track {
            artist: artist.to_owned(),
            ..Track::for_tests(title)
         }
      };
      show_for_tests(Shelf {
         queue: Load::Ready(Queue {
            recent: vec![by("known", ""), by("known", "Pashanim")],
            ..Queue::default()
         }),
         ..Shelf::empty()
      });
      let (mut web, requests) = server(respond);
      let (mut own, _) = server(respond);
      let mut tracks = [by("known", ""), by("new", ""), by("there", "Luciano"), by("gone", "")];
      add_artists(&mut web, &mut own, tracks.iter_mut());
      assert_eq!(tracks.map(|track| track.artist), ["Pashanim", "Dido, Sido", "Luciano", ""]);
      assert_eq!(requests.try_iter().count(), 1, "one request for all of them");
      stop();
   }
}
