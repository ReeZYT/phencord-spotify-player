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
   cover,
   session::{
      Spotify,
      now_ms,
   },
   state::{
      NowPlaying,
      Repeat,
   },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
   Toggle,
   Previous,
   Next,
   Shuffle(bool),
   Repeat(Repeat),
   Seek(u64),
}

/// Spotify needs a moment until it reports the change.
const AFTER_COMMAND: Duration = Duration::from_millis(300);
const WHILE_PAUSED: Duration = Duration::from_secs(1);
const WHILE_CLOSED: Duration = Duration::from_secs(3);
const NO_MEDIA_SESSIONS: Duration = Duration::from_secs(30);
/// If Discord hasn't drawn the panel for this long, our view id is probably
/// outdated and only a full redraw helps.
const VIEW_OUTDATED_MS: u64 = 10_000;
const MAX_COMMANDS: usize = 16;

struct Queue {
   /// Goes up when the plugin is turned on or off, that's how an old thread
   /// notices that it has to end.
   generation: u64,
   commands:   VecDeque<Command>,
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue {
   generation: 0,
   commands:   VecDeque::new(),
});
static WAKE_UP: Condvar = Condvar::new();
static NOW: RwLock<Option<NowPlaying>> = RwLock::new(None);
/// Discord's view that contains the panel, 0 if we haven't seen it yet.
static VIEW: AtomicU64 = AtomicU64::new(0);
static LAST_DRAWN: AtomicU64 = AtomicU64::new(0);

fn queue() -> MutexGuard<'static, Queue> {
   QUEUE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn start() {
   let generation = next_generation();
   let thread = std::thread::Builder::new()
      .name("phencord-spotify".to_owned())
      .spawn(move || run(generation));
   if let Err(e) = thread {
      log::warn!("spotify player: could not start the thread: {e}");
   }
}

pub(super) fn stop() {
   next_generation();
   set(None);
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
   if queue.commands.len() < MAX_COMMANDS {
      queue.commands.push_back(command);
      WAKE_UP.notify_all();
   }
}

pub(super) fn current() -> Option<NowPlaying> {
   NOW.read().unwrap_or_else(PoisonError::into_inner).clone()
}

pub(super) fn set(now: Option<NowPlaying>) {
   *NOW.write().unwrap_or_else(PoisonError::into_inner) = now;
}

/// Changes what the player shows right away, without waiting for Spotify.
pub(super) fn change<T>(change: impl FnOnce(&mut NowPlaying) -> Option<T>) -> Option<T> {
   change(
      NOW.write()
         .unwrap_or_else(PoisonError::into_inner)
         .as_mut()?,
   )
}

/// Discord is drawing the panel right now, in this view.
pub(super) fn panel_drawn(view: Option<u64>) {
   VIEW.store(view.unwrap_or(0), Ordering::Relaxed);
   LAST_DRAWN.store(now_ms(), Ordering::Relaxed);
}

/// Redraws only the panel, or everything if its height changes (`full`).
pub(super) fn redraw(full: bool) {
   let view = VIEW.load(Ordering::Relaxed);
   if full || view == 0 || !crate::actions::notify_view(view) {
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
      if !queue.commands.is_empty() || left.is_zero() {
         return Some(queue.commands.drain(..).collect());
      }
      queue = WAKE_UP
         .wait_timeout(queue, left)
         .unwrap_or_else(PoisonError::into_inner)
         .0;
   }
}

fn run(generation: u64) {
   if let Some(dir) = cover::dir() {
      cover::remove_old(&dir);
   }
   let mut connection = None;
   let mut pause = Duration::ZERO;
   let mut last_full_redraw = 0;
   while let Some(commands) = wait(generation, pause) {
      if connection.is_none() {
         connection = Spotify::connect()
            .inspect_err(|e| log::warn!("spotify player: no access to the media sessions: {e}"))
            .ok();
      }
      let Some(spotify) = &mut connection else {
         pause = NO_MEDIA_SESSIONS;
         continue;
      };

      if !commands.is_empty() {
         for command in commands {
            if let Err(e) = spotify.run(command) {
               log::warn!("spotify player: {command:?} failed: {e}");
            }
         }
         pause = AFTER_COMMAND;
         continue;
      }

      let song = spotify.poll().unwrap_or_else(|e| {
         // Happens when Spotify was just closed, so connect again next time.
         log::info!("spotify player: no answer: {e}");
         connection = None;
         None
      });
      let time = now_ms();
      let before = current();
      let now = song.map(|song| NowPlaying::update(before.as_ref(), song, time));
      pause = pause_after(now.as_ref(), time);
      if queue().generation != generation {
         return;
      }
      set(now.clone());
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
      not_drawn_for > VIEW_OUTDATED_MS && time - *last_full_redraw > VIEW_OUTDATED_MS;
   let full = appeared_or_gone || is_outdated;
   if full {
      *last_full_redraw = time;
   }
   redraw(full);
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
mod tests {
   use super::*;

   #[test]
   fn updates_right_after_every_second() {
      assert_eq!(until_next_second(4_000), Duration::from_millis(1_020));
      assert_eq!(until_next_second(4_400), Duration::from_millis(620));
      assert_eq!(until_next_second(4_990), Duration::from_millis(200));
   }

   #[test]
   fn commands_stay_in_order_until_the_plugin_is_off() {
      let _lock = super::super::tests::lock();
      let generation = next_generation();
      assert_eq!(wait(generation, Duration::ZERO), Some(vec![]));

      send(Command::Next);
      send(Command::Seek(7));
      assert_eq!(
         wait(generation, Duration::from_secs(60)),
         Some(vec![Command::Next, Command::Seek(7)])
      );

      for _ in 0..40 {
         send(Command::Toggle);
      }
      assert_eq!(wait(generation, Duration::ZERO).map(|c| c.len()), Some(MAX_COMMANDS));

      send(Command::Next);
      stop();
      assert_eq!(wait(generation, Duration::from_secs(60)), None);
   }
}
