//! Background thread that talks to Spotify, so Discord never has to wait for
//! it.

use std::{
   collections::VecDeque,
   sync::{
      Condvar,
      Mutex,
      MutexGuard,
      PoisonError,
      RwLock,
      atomic::{
         AtomicU64,
         Ordering,
      },
   },
   time::{
      Duration,
      Instant,
   },
};

use super::{
   activity,
   cover,
   effects,
   library,
   lyrics::Finder,
   source::{
      Source,
      now_ms,
   },
   state::{
      NowPlaying,
      Repeat,
   },
   suggestions,
   ticker,
   together,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
   Toggle,
   Previous,
   Next,
   Shuffle(bool),
   Repeat(Repeat),
   Seek(u64),
   /// In percent.
   Volume(u8),
}

/// Spotify needs a moment until it reports the change.
const AFTER_COMMAND: Duration = Duration::from_millis(300);
const BETWEEN_VOLUMES: Duration = Duration::from_millis(250);
const WHILE_PAUSED: Duration = Duration::from_secs(1);
const WHILE_CLOSED: Duration = Duration::from_secs(3);
/// If Discord hasn't drawn the panel for this long, our view id is probably
/// outdated and only a full redraw helps.
const VIEW_OUTDATED_MS: u64 = 3_000;
/// Discord draws nothing while it's minimized, so don't try that all the time.
const BETWEEN_FULL_REDRAWS_MS: u64 = 10_000;
const MAX_COMMANDS: usize = 16;

struct Queue {
   /// Goes up when the plugin is turned on or off, that's how an old thread
   /// notices that it has to end.
   generation: u64,
   commands:   VecDeque<Command>,
   /// Look at Spotify right away.
   hurry:      bool,
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue {
   generation: 0,
   commands:   VecDeque::new(),
   hurry:      false,
});
static WAKE_UP: Condvar = Condvar::new();
static NOW: RwLock<Option<NowPlaying>> = RwLock::new(None);
/// Discord's view that contains the panel, 0 if we haven't seen it yet.
static VIEW: AtomicU64 = AtomicU64::new(0);
static LAST_DRAWN: AtomicU64 = AtomicU64::new(0);
static WANTED: RwLock<Wanted> = RwLock::new(Wanted {
   other_devices: true,
   volume:        true,
   lyrics:        true,
});

/// What the user turned on in the settings.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wanted {
   pub(super) other_devices: bool,
   pub(super) volume:        bool,
   pub(super) lyrics:        bool,
}

fn queue() -> MutexGuard<'static, Queue> {
   QUEUE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn set_wanted(wanted: Wanted) {
   *WANTED.write().unwrap_or_else(PoisonError::into_inner) = wanted;
}

pub(super) fn start() {
   let generation = next_generation();
   let threads: [(&str, fn(u64)); 3] =
      [("phencord-spotify", run), ("phencord-spotify-words", ticker::run), ("phencord-spotify-bar", effects::run)];
   for (name, run) in threads {
      let thread = std::thread::Builder::new().name(name.to_owned()).spawn(move || run(generation));
      if let Err(e) = thread {
         log::warn!("spotify player: could not start the thread {name}: {e}");
      }
   }
}

pub(super) fn stop() {
   next_generation();
   set(None);
}

pub(super) fn is_current(generation: u64) -> bool {
   queue().generation == generation
}

fn next_generation() -> u64 {
   let mut queue = queue();
   queue.generation += 1;
   queue.commands.clear();
   WAKE_UP.notify_all();
   queue.generation
}

pub(super) fn send(command: Command) {
   let mut queue = queue();
   if let (Command::Volume(_), Some(last @ Command::Volume(_)))
   | (Command::Seek(_), Some(last @ Command::Seek(_))) = (command, queue.commands.back_mut())
   {
      // Only the last click counts.
      *last = command;
   } else if queue.commands.len() < MAX_COMMANDS {
      queue.commands.push_back(command);
      WAKE_UP.notify_all();
   }
}

/// The song has probably changed.
pub(super) fn hurry() {
   queue().hurry = true;
   WAKE_UP.notify_all();
}

pub(super) fn current() -> Option<NowPlaying> {
   NOW.read().unwrap_or_else(PoisonError::into_inner).clone()
}

pub(super) fn set(now: Option<NowPlaying>) {
   *NOW.write().unwrap_or_else(PoisonError::into_inner) = now;
   ticker::song_changed();
}

/// Changes what the player shows right away, without waiting for Spotify.
pub(super) fn change<T>(change: impl FnOnce(&mut NowPlaying) -> Option<T>) -> Option<T> {
   let result = change(
      NOW.write()
         .unwrap_or_else(PoisonError::into_inner)
         .as_mut()?,
   );
   ticker::song_changed();
   result
}

/// Discord is drawing the panel right now, in this view.
pub(super) fn panel_drawn(view: Option<u64>) {
   VIEW.store(view.unwrap_or(0), Ordering::Relaxed);
   LAST_DRAWN.store(now_ms(), Ordering::Relaxed);
   effects::was_drawn();
   if !library::shows_lyrics() {
      ticker::was_drawn();
   }
}

/// Redraws only the panel, or everything if its height changes (`full`). The big
/// player isn't in the panel.
pub(super) fn redraw(full: bool) {
   let view = VIEW.load(Ordering::Relaxed);
   if full || library::is_open() || view == 0 || !crate::actions::notify_view(view) {
      crate::ui_tap::request_refresh();
   }
}

/// Sleeps for `pause` or until there are commands. `None` means the plugin was
/// turned off.
fn wait(generation: u64, pause: Duration) -> Option<Vec<Command>> {
   let until = Instant::now() + pause;
   let mut queue = queue();
   loop {
      if queue.generation != generation {
         return None;
      }
      let left = until.saturating_duration_since(Instant::now());
      if queue.hurry || !queue.commands.is_empty() || left.is_zero() {
         queue.hurry = false;
         return Some(queue.commands.drain(..).collect());
      }
      queue = WAKE_UP
         .wait_timeout(queue, left)
         .unwrap_or_else(PoisonError::into_inner)
         .0;
   }
}

/// Redraws only what shows the lyrics, for the next word.
pub(super) fn redraw_lyrics() {
   if library::shows_lyrics() {
      redraw(true);
   } else {
      // No full redraw if this fails, that's too much work for a single word.
      crate::actions::notify_view(VIEW.load(Ordering::Relaxed));
   }
}

/// Redraws only what shows the bar of the song, for the next frame of its effect.
pub(super) fn redraw_bar() {
   if library::is_open() {
      redraw(true);
   } else {
      crate::actions::notify_view(VIEW.load(Ordering::Relaxed));
   }
}

fn run(generation: u64) {
   if let Some(dir) = cover::dir() {
      cover::remove_old(&dir);
   }
   let mut source = Source::new();
   let mut finder = Finder::new();
   let mut pause = Duration::ZERO;
   let mut last_full_redraw = 0;
   while let Some(commands) = wait(generation, pause) {
      if !commands.is_empty() {
         for command in commands {
            source.run(command);
            if matches!(command, Command::Volume(_)) {
               // Dragging the slider would send way too many otherwise.
               std::thread::sleep(BETWEEN_VOLUMES);
            }
         }
         pause = AFTER_COMMAND;
         continue;
      }

      let wanted = *WANTED.read().unwrap_or_else(PoisonError::into_inner);
      let mut song = source.poll(wanted);
      let time = now_ms();
      if let Some(song) = &mut song {
         suggestions::follow(song, time);
      }
      if wanted.lyrics {
         if let Some(song) = song.as_mut().filter(|song| !song.is_idle) {
            song.lyrics = finder.get(song, time);
         }
      }
      let before = current();
      let now = song.map(|song| NowPlaying::update(before.as_ref(), song, time));
      pause = pause_after(now.as_ref(), time);
      if !is_current(generation) {
         return;
      }
      set(now.clone());
      library::follow(now.as_ref().map(NowPlaying::song));
      library::keep_up();
      together::check(now.as_ref(), time);
      activity::keep_up(time);
      redraw_if_needed(before.as_ref(), now.as_ref(), time, &mut last_full_redraw);
   }
}

fn redraw_if_needed(
   before: Option<&NowPlaying>,
   now: Option<&NowPlaying>,
   time: u64,
   last_full_redraw: &mut u64,
) {
   let appeared_or_gone = now.is_some() != before.is_some();
   let has_changed = match (before, now) {
      (Some(before), Some(now)) => !now.looks_like(before),
      _ => appeared_or_gone,
   };
   let is_playing = now.is_some_and(|now| now.song().is_playing);
   if !has_changed && !is_playing {
      return;
   }
   let not_drawn_for = time.saturating_sub(LAST_DRAWN.load(Ordering::Relaxed));
   let is_outdated =
      not_drawn_for > VIEW_OUTDATED_MS && time - *last_full_redraw > BETWEEN_FULL_REDRAWS_MS;
   let new_height = rows(before) != rows(now);
   let full = new_height || is_outdated;
   if full {
      *last_full_redraw = time;
   }
   redraw(full);
}

/// Which rows the player has, they decide how high it is.
fn rows(now: Option<&NowPlaying>) -> Option<[bool; 3]> {
   let song = now?.song();
   Some([song.lyrics.is_some(), song.duration_ms > 0, song.can_control])
}

fn pause_after(now: Option<&NowPlaying>, time: u64) -> Duration {
   match now {
      Some(now) if now.song().is_playing => until_next_second(now.position(time)),
      Some(_) => WHILE_PAUSED,
      None => WHILE_CLOSED,
   }
}

/// A bit later than the full second, otherwise the same time could show twice.
fn until_next_second(position: u64) -> Duration {
   Duration::from_millis(1_020 - position % 1_000).max(Duration::from_millis(200))
}

#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;
