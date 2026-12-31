//! Plays the sounds. It gives the microphone and your speakers a bit of them every few
//! milliseconds, always slightly ahead of time.

use std::{
   sync::{
      Arc,
      Mutex,
      MutexGuard,
      PoisonError,
      atomic::{
         AtomicBool,
         Ordering,
      },
   },
   thread,
   time::{
      Duration,
      Instant,
   },
};

use super::{
   board,
   changes,
   decode::{
      decode,
      level,
   },
   files,
   media,
   mix::{
      Playing,
      gain_of,
      mix,
   },
   redraw,
   shared::RATE,
   texts::say_with,
};

/// Windows wakes us up too late if a game needs the whole processor, so this many samples
/// are always ready.
const AHEAD: usize = RATE * 150 / 1000;
const PAUSE: Duration = Duration::from_millis(10);
/// The PC was asleep or very busy. Go on from there instead of catching up.
const TOO_LATE: usize = RATE / 2;

/// The window shows how far a sound is, in every one of these many steps of the loop.
const STEPS_BETWEEN_REDRAWS: usize = 20;

/// The settings of the plugin.
pub(super) static ONLY_ONE: AtomicBool = AtomicBool::new(false);
pub(super) static SAME_LOUDNESS: AtomicBool = AtomicBool::new(false);

struct Stage {
   playing:    Vec<Playing>,
   has_thread: bool,
}

/// What the bar at the bottom shows.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Now {
   pub(super) id:        String,
   pub(super) is_secret: bool,
   /// From 0 to 1.
   pub(super) progress:  f32,
   pub(super) ms:        u64,
   pub(super) length_ms: u64,
   /// How many other ones play.
   pub(super) others:    usize,
}

static STAGE: Mutex<Stage> = Mutex::new(Stage {
   playing:    Vec::new(),
   has_thread: false,
});

fn stage() -> MutexGuard<'static, Stage> {
   STAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How often this sound plays right now.
pub(super) fn count(id: &str) -> usize {
   stage().playing.iter().filter(|one| one.id == id && !one.is_ending).count()
}

/// The sound that was started last.
pub(super) fn now() -> Option<Now> {
   let stage = stage();
   let mut playing = stage.playing.iter().filter(|one| !one.is_ending);
   let last = playing.next_back()?;
   let ms = |samples: usize| (samples * 1000 / RATE) as u64;
   Some(Now {
      id:        last.id.clone(),
      is_secret: last.is_secret,
      progress:  last.at as f32 / last.samples.len() as f32,
      ms:        ms(last.at),
      length_ms: ms(last.samples.len()),
      others:    playing.count(),
   })
}

/// Moves that sound, `step` is from 0 to 100.
pub(super) fn seek(step: u64) {
   let mut stage = stage();
   if let Some(last) = stage.playing.iter_mut().rfind(|one| !one.is_ending) {
      last.at = last.samples.len() * step.min(100) as usize / 100;
      // Starts softly, it would click otherwise.
      last.gain = 0.0;
   }
}

/// Starts the sound, on top of everything that plays already, even of itself. With
/// [`ONLY_ONE`] it stops if it's playing.
pub(super) fn play(id: &str, is_secret: bool) {
   if ONLY_ONE.load(Ordering::Relaxed) && count(id) > 0 {
      stop(id);
      return;
   }
   let known = stage().playing.iter().find(|one| one.id == id).map(|one| Arc::clone(&one.samples));
   if let Some(samples) = known {
      changes::was_played(id);
      start(Playing::new(id.to_owned(), samples, is_secret));
      return;
   }
   let Some(path) = files::path_of(id) else {
      return;
   };
   let id = id.to_owned();
   // Long files take a moment.
   let started = thread::Builder::new().name("phencord-soundboard-file".to_owned()).spawn(move || {
      match decode(&path) {
         Ok(mut samples) => {
            if SAME_LOUDNESS.load(Ordering::Relaxed) {
               level(&mut samples);
            }
            changes::was_played(&id);
            start(Playing::new(id, Arc::new(samples), is_secret));
         },
         Err(e) => {
            log::warn!("soundboard: can't read a sound: {e}");
            board::tell(say_with("Can't play {}, the file is broken or an unknown format", files::name_of(&id)));
         },
      }
      redraw();
   });
   if let Err(e) = started {
      log::warn!("soundboard: can't play anything: {e}");
   }
}

/// Stops this sound, no matter how often it plays.
pub(super) fn stop(id: &str) {
   stage().playing.iter_mut().filter(|one| one.id == id).for_each(|one| one.is_ending = true);
}

pub(super) fn stop_all() {
   stage().playing.iter_mut().for_each(|one| one.is_ending = true);
}

fn start(playing: Playing) {
   let mut stage = stage();
   if ONLY_ONE.load(Ordering::Relaxed) {
      stage.playing.iter_mut().for_each(|one| one.is_ending = true);
   }
   stage.playing.push(playing);
   if !stage.has_thread {
      let started = thread::Builder::new().name("phencord-soundboard".to_owned()).spawn(run);
      stage.has_thread = started.is_ok();
      if let Err(e) = started {
         log::warn!("soundboard: can't play anything: {e}");
         stage.playing.clear();
      }
   }
}

/// Ends when nothing plays anymore.
fn run() {
   let started = Instant::now();
   let mut sent = 0;
   let mut is_sending = false;
   for step in 1_usize.. {
      let due = (started.elapsed().as_secs_f64() * RATE as f64) as usize + AHEAD;
      let count = (due - sent).min(TOO_LATE);
      sent = due;
      let own_gain = board::own_gain();
      let mut stage = stage();
      let before = stage.playing.len();
      if before == 0 {
         stage.has_thread = false;
         return;
      }
      let block = mix(&mut stage.playing, count, own_gain, |id| gain_of(board::volume(id)));
      let has_ended = stage.playing.len() < before;
      drop(stage);
      if let Some(samples) = &block.microphone {
         media::send(samples, if is_sending { 0 } else { AHEAD });
      }
      is_sending = block.microphone.is_some();
      #[cfg(all(target_os = "windows", not(test)))]
      super::speakers::send(&block.speakers);
      if (has_ended || step.is_multiple_of(STEPS_BETWEEN_REDRAWS)) && board::is_open() {
         redraw();
      }
      thread::sleep(PAUSE);
   }
}
