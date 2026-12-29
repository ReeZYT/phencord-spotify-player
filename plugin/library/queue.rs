//! What plays next and what has played, for the side of the big player.

use super::{
   super::soloist,
   Load,
   Track,
   web::{
      Problem,
      Web,
   },
   worker::{
      change,
      either,
   },
};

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
         Ok(live.upcoming.iter().filter_map(|next| Some((origin(&next.source), track(next)?))).collect())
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

   fn recent(&mut self) -> Result<Vec<Track>, Problem> {
      let answer = self.get("/me/player/recently-played", &[("limit", "20")])?;
      Ok(super::answers::recent(&answer))
   }
}
