//! Looks for the lyrics of the current song without holding up the player.

use std::sync::{
   Arc,
   mpsc::{
      self,
      Receiver,
      TryRecvError,
   },
};

use super::{
   super::{
      state::Song,
      worker,
   },
   Lyrics,
   lrclib::{
      self,
      Answer,
      Track,
   },
};

/// Right after a skip Windows may still report the length of the old song. This
/// also saves requests while you skip through a playlist.
const SETTLE_MS: u64 = 700;
const MAX_TRIES: u8 = 3;

enum Search {
   /// Starts at this time, in ms since 1970.
   Planned(u64),
   Running(Receiver<Answer>),
   Done,
}

pub(in super::super) struct Finder {
   track:      Option<Track>,
   search:     Search,
   tries_left: u8,
   shown:      Option<Arc<Lyrics>>,
}

impl Finder {
   pub(in super::super) const fn new() -> Self {
      Self {
         track:      None,
         search:     Search::Done,
         tries_left: 0,
         shown:      None,
      }
   }

   /// The lyrics of this song, as far as we have them.
   pub(in super::super) fn get(&mut self, song: &Song, time: u64) -> Option<Arc<Lyrics>> {
      let track = track_of(song);
      if self.track != track {
         self.search = if track.is_some() {
            Search::Planned(time + SETTLE_MS)
         } else {
            Search::Done
         };
         // Keep the space until we know more, otherwise the player would shrink
         // and grow with every new song.
         self.shown = self
            .shown
            .take()
            .filter(|_| track.is_some())
            .map(|_| Arc::default());
         self.tries_left = MAX_TRIES;
         self.track = track;
      }
      self.go_on(time, lrclib::find);
      self.shown.clone()
   }

   fn go_on(&mut self, time: u64, find: fn(&Track) -> Answer) {
      match &self.search {
         Search::Planned(at) if time >= *at => {
            if let Some(track) = self.track.clone() {
               self.tries_left = self.tries_left.saturating_sub(1);
               self.search = start(track, find);
            }
         },
         Search::Running(answer) => {
            match answer.try_recv() {
               Ok(answer) => self.finish(answer, time),
               Err(TryRecvError::Empty) => {},
               Err(TryRecvError::Disconnected) => self.give_up(),
            }
         },
         Search::Planned(_) | Search::Done => {},
      }
   }

   fn finish(&mut self, answer: Answer, time: u64) {
      match answer {
         Ok(lyrics) => {
            self.shown = lyrics.map(Arc::new);
            self.search = Search::Done;
         },
         Err(failed) => {
            log::info!("spotify player: could not load the lyrics: {}", failed.why);
            self.give_up();
            if self.tries_left > 0 {
               self.search = Search::Planned(time + failed.retry_ms);
            }
         },
      }
   }

   fn give_up(&mut self) {
      self.shown = None;
      self.search = Search::Done;
   }
}

/// `None` for ads and everything else that can't have lyrics.
fn track_of(song: &Song) -> Option<Track> {
   let is_complete = !song.artist.is_empty() && song.duration_ms > 0;
   is_complete.then(|| {
      Track {
         title:   song.title.clone(),
         artist:  song.artist.clone(),
         album:   song.album.clone(),
         seconds: (song.duration_ms + 500) / 1_000,
      }
   })
}

fn start(track: Track, find: fn(&Track) -> Answer) -> Search {
   let (sender, receiver) = mpsc::channel();
   let thread = std::thread::Builder::new()
      .name("phencord-lyrics".to_owned())
      .spawn(move || {
         // Nobody listens anymore if the song has changed in the meantime.
         if sender.send(find(&track)).is_ok() {
            worker::hurry();
         }
      });
   match thread {
      Ok(_) => Search::Running(receiver),
      Err(e) => {
         log::warn!("spotify player: could not start the thread for the lyrics: {e}");
         Search::Done
      },
   }
}

#[cfg(test)]
#[path = "finder_tests.rs"]
mod tests;
