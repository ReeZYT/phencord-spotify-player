//! Asks Spotify in the background, so that Discord never waits for it.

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
      Now,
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

/// Spotify needs a moment before it tells about what it was asked to do.
const AFTER_A_COMMAND: Duration = Duration::from_millis(300);
const WHILE_PAUSED: Duration = Duration::from_secs(1);
const WHILE_CLOSED: Duration = Duration::from_secs(3);
/// When the panel was not laid out for so long, the view may be another one.
const VIEW_IS_LOST_MS: u64 = 10_000;
/// More clicks than this at once are not meant.
const MAX_WAITING: usize = 16;

struct Mailbox {
   /// Changes when the plugin goes on or off, the thread before ends then.
   turn:     u64,
   commands: VecDeque<Command>,
}

static MAILBOX: Mutex<Mailbox> = Mutex::new(Mailbox {
   turn:     0,
   commands: VecDeque::new(),
});
static BELL: Condvar = Condvar::new();
static NOW: RwLock<Option<Now>> = RwLock::new(None);
/// Discord's view with the panel in it, 0 until it was seen.
static VIEW: AtomicU64 = AtomicU64::new(0);
static LAID_OUT_AT: AtomicU64 = AtomicU64::new(0);

fn mailbox() -> MutexGuard<'static, Mailbox> {
   MAILBOX.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn start() {
   let turn = next_turn();
   let thread = std::thread::Builder::new()
      .name("phencord-spotify".to_owned())
      .spawn(move || run(turn));
   if let Err(e) = thread {
      log::warn!("spotify player: no thread for it: {e}");
   }
}

pub(super) fn stop() {
   next_turn();
   set(None);
}

fn next_turn() -> u64 {
   let mut mailbox = mailbox();
   mailbox.turn += 1;
   mailbox.commands.clear();
   BELL.notify_all();
   mailbox.turn
}

pub(super) fn send(command: Command) {
   let mut mailbox = mailbox();
   if mailbox.commands.len() < MAX_WAITING {
      mailbox.commands.push_back(command);
      BELL.notify_all();
   }
}

pub(super) fn current() -> Option<Now> {
   NOW.read().unwrap_or_else(PoisonError::into_inner).clone()
}

pub(super) fn set(now: Option<Now>) {
   *NOW.write().unwrap_or_else(PoisonError::into_inner) = now;
}

/// Changes what shows at once, before Spotify answers.
pub(super) fn change<T>(how: impl FnOnce(&mut Now) -> Option<T>) -> Option<T> {
   how(NOW
      .write()
      .unwrap_or_else(PoisonError::into_inner)
      .as_mut()?)
}

pub(super) fn laid_out(view: Option<u64>) {
   VIEW.store(view.unwrap_or(0), Ordering::Relaxed);
   LAID_OUT_AT.store(now_ms(), Ordering::Relaxed);
}

/// Draws the panel again. Its lists around it end elsewhere when the player
/// comes or goes, that takes the `whole` window.
pub(super) fn redraw(whole: bool) {
   let view = VIEW.load(Ordering::Relaxed);
   if whole || view == 0 || !crate::actions::notify_view(view) {
      crate::ui_tap::request_refresh();
   }
}

/// What was asked for in the meantime, nothing after `pause`. `None` once the
/// plugin is off.
fn wait(turn: u64, pause: Duration) -> Option<Vec<Command>> {
   let until = Instant::now() + pause;
   let mut mailbox = mailbox();
   loop {
      if mailbox.turn != turn {
         return None;
      }
      let left = until.saturating_duration_since(Instant::now());
      if !mailbox.commands.is_empty() || left.is_zero() {
         return Some(mailbox.commands.drain(..).collect());
      }
      mailbox = BELL
         .wait_timeout(mailbox, left)
         .unwrap_or_else(PoisonError::into_inner)
         .0;
   }
}

fn run(turn: u64) {
   if let Some(dir) = cover::dir() {
      cover::sweep(&dir);
   }
   let mut spotify = None;
   let mut pause = Duration::ZERO;
   let mut last_whole = 0;
   while let Some(commands) = wait(turn, pause) {
      if spotify.is_none() {
         spotify = Spotify::open()
            .inspect_err(|e| log::warn!("spotify player: Windows tells nothing: {e}"))
            .ok();
      }
      let Some(open) = &mut spotify else {
         pause = WHILE_CLOSED * 10;
         continue;
      };
      if !commands.is_empty() {
         for command in commands {
            if let Err(e) = open.obey(command) {
               log::warn!("spotify player: {command:?} failed: {e}");
            }
         }
         pause = AFTER_A_COMMAND;
         continue;
      }
      let report = match open.look() {
         Ok(report) => report,
         Err(e) => {
            // Spotify may just have closed. The next look starts afresh.
            log::info!("spotify player: no answer: {e}");
            spotify = None;
            None
         },
      };
      let time = now_ms();
      let before = current();
      let now = report.map(|song| Now::follow(before.as_ref(), song, time));
      let came_or_went = now.is_some() != before.is_some();
      let is_new = match (&now, &before) {
         (Some(now), Some(before)) => !now.looks_like(before),
         _ => came_or_went,
      };
      let runs = now.as_ref().is_some_and(|now| now.song().is_playing);
      pause = match &now {
         Some(now) if runs => until_next_second(now.position(time)),
         Some(_) => WHILE_PAUSED,
         None => WHILE_CLOSED,
      };
      // Off in the meantime.
      if mailbox().turn != turn {
         return;
      }
      set(now);
      if is_new || runs {
         let unseen = time.saturating_sub(LAID_OUT_AT.load(Ordering::Relaxed));
         let is_lost = unseen > VIEW_IS_LOST_MS && time - last_whole > VIEW_IS_LOST_MS;
         if came_or_went || is_lost {
            last_whole = time;
         }
         redraw(came_or_went || is_lost);
      }
   }
}

fn until_next_second(position: u64) -> Duration {
   // A little later, or a second would show twice.
   Duration::from_millis(1_020 - position % 1_000).max(Duration::from_millis(200))
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn the_time_moves_on_with_every_second() {
      assert_eq!(until_next_second(4_000), Duration::from_millis(1_020));
      assert_eq!(until_next_second(4_400), Duration::from_millis(620));
      assert_eq!(until_next_second(4_990), Duration::from_millis(200));
   }

   #[test]
   fn clicks_are_kept_in_order_and_end_with_the_plugin() {
      let _alone = super::super::tests::alone();
      let turn = next_turn();
      assert_eq!(wait(turn, Duration::ZERO), Some(vec![]));
      send(Command::Next);
      send(Command::Seek(7));
      assert_eq!(
         wait(turn, Duration::from_secs(60)),
         Some(vec![Command::Next, Command::Seek(7)])
      );
      for _ in 0..40 {
         send(Command::Toggle);
      }
      assert_eq!(wait(turn, Duration::ZERO).map(|c| c.len()), Some(MAX_WAITING));
      send(Command::Next);
      stop();
      assert_eq!(wait(turn, Duration::from_secs(60)), None);
   }
}
