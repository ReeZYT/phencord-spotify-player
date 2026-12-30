//! The thread that keeps Soloist running.

use std::{
   path::{
      Path,
      PathBuf,
   },
   sync::{
      Mutex,
      PoisonError,
   },
   thread::sleep,
   time::{
      Duration,
      Instant,
   },
};

use anyhow::{
   Context as _,
   Result,
   bail,
};

use super::{
   Status,
   super::{
      files,
      preferences::Sound,
      source::now_ms,
   },
   install,
   is_current,
   memory::Memory,
   messages::Live,
   process::{
      self,
      Process,
   },
   session,
   set_live,
   set_status,
   take_orders,
};

/// The key arrives letter by letter while it's typed in.
const WHILE_TYPING: Duration = Duration::from_secs(2);
const START_TIMEOUT: Duration = Duration::from_secs(30);
const FIRST_RETRY: Duration = Duration::from_secs(5);
const MAX_RETRY: Duration = Duration::from_secs(5 * 60);
/// If it ran for this long before it ended, it can start again right away.
const RAN_WELL: Duration = Duration::from_secs(60);
/// How Soloist ends when the build is too old.
const TOO_OLD: i32 = 10;

/// Two at the same time would fight over the same files.
static ONLY_ONE: Mutex<()> = Mutex::new(());

/// Waits a bit if somebody `is_typing` the key.
pub(super) fn start(generation: u64, key: String, sound: Sound, is_typing: bool) {
   let thread = std::thread::Builder::new()
      .name("phencord-spotify-soloist".to_owned())
      .spawn(move || {
         if is_typing && !pause(generation, WHILE_TYPING) {
            return;
         }
         let _only_one = ONLY_ONE.lock().unwrap_or_else(PoisonError::into_inner);
         run(generation, &key, sound);
      });
   if let Err(e) = thread {
      log::warn!("spotify player: could not start the thread for Soloist: {e}");
      set_status(generation, Status::Failed);
   }
}

/// Returns `false` if the settings changed in the meantime.
fn pause(generation: u64, pause: Duration) -> bool {
   let until = Instant::now() + pause;
   while Instant::now() < until && is_current(generation) {
      sleep(Duration::from_millis(100));
   }
   is_current(generation)
}

fn run(generation: u64, key: &str, sound: Sound) {
   let Some(dir) = files::dir() else {
      log::warn!("spotify player: there is no folder for Soloist");
      set_status(generation, Status::Failed);
      return;
   };
   let mut retry = FIRST_RETRY;
   while is_current(generation) {
      let started = Instant::now();
      let result = keep(generation, key, sound, &dir);
      if !is_current(generation) {
         return;
      }
      if let Err(e) = result {
         log::warn!("spotify player: {e:#}");
         set_status(generation, Status::Failed);
      }
      set_live(generation, &Live::NOTHING);
      if started.elapsed() > RAN_WELL {
         retry = FIRST_RETRY;
      }
      if !pause(generation, retry) {
         return;
      }
      retry = (retry * 2).min(MAX_RETRY);
   }
}

/// Starts Soloist and stays connected until it ends or the settings change.
fn keep(generation: u64, key: &str, sound: Sound, dir: &Path) -> Result<()> {
   let exe = exe(generation, dir)?;
   if !is_current(generation) {
      return Ok(());
   }
   set_status(generation, Status::Starting);
   process::save_key(&exe, &dir.join("data"), key)?;
   let mut memory = Memory::load(dir);
   let mut process = Process::start(&exe, dir, memory.volume, sound, key)?;
   let port = wait_for_port(generation, dir, &mut process)?;
   let mut session = session::connect(port)?;
   log::info!("spotify player: Soloist is running");
   while is_current(generation) {
      check(&mut process, dir)?;
      let time = now_ms();
      for order in take_orders(generation) {
         session.run(order, time)?;
      }
      session.read(now_ms)?;
      session.go_on(&memory, time)?;
      set_status(generation, match session.status() {
         Status::NotPaired if process.is_key_refused() => Status::WrongKey,
         status => status,
      });
      set_live(generation, &session.live);
      memory.update(&session.live);
      memory.save(time);
   }
   Ok(())
}

fn exe(generation: u64, dir: &Path) -> Result<PathBuf> {
   let old = install::find(dir);
   if let Some(exe) = old.as_ref().filter(|_| !install::is_old(dir)) {
      return Ok(exe.clone());
   }
   set_status(generation, Status::Downloading);
   match (install::download(dir), old) {
      (Ok(exe), _) => {
         log::info!("spotify player: got the newest Soloist");
         Ok(exe)
      },
      (Err(e), Some(_)) => {
         log::info!("spotify player: could not get a newer Soloist: {e:#}");
         install::find(dir).context("the old Soloist is gone")
      },
      (Err(e), None) => Err(e).context("could not download Soloist"),
   }
}

fn wait_for_port(generation: u64, dir: &Path, process: &mut Process) -> Result<u16> {
   let until = Instant::now() + START_TIMEOUT;
   while Instant::now() < until && is_current(generation) {
      check(process, dir)?;
      if let Some(port) = process::port(dir) {
         return Ok(port);
      }
      sleep(Duration::from_millis(100));
   }
   bail!("Soloist didn't start in time")
}

/// An error if it has ended.
fn check(process: &mut Process, dir: &Path) -> Result<()> {
   let Some(status) = process.ended() else {
      return Ok(());
   };
   if status.code() == Some(TOO_OLD) {
      install::forget(dir);
   }
   bail!("Soloist has ended: {status}")
}
