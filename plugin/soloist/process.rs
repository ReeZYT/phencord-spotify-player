//! Soloist itself, a program without a window.

use std::{
   fs,
   io::{
      BufRead as _,
      BufReader,
      Read,
      Write as _,
   },
   path::Path,
   process::{
      Child,
      Command,
      ExitStatus,
      Stdio,
   },
   sync::{
      Arc,
      atomic::{
         AtomicBool,
         Ordering,
      },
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
   ensure,
};

use super::{
   DEVICE_NAME,
   super::preferences::Sound,
};

const KEY_TIMEOUT: Duration = Duration::from_secs(15);
/// Soloist writes the port it uses into this file.
const PORT_FILE: &str = "ws.port";
const CACHE_MB: &str = "500";
/// Enough to see what's wrong without flooding the log.
const MAX_LOG_LINES: usize = 100;

/// Without this Windows would show a console for a moment.
pub(super) fn hidden(command: &mut Command) -> &mut Command {
   #[cfg(target_os = "windows")]
   {
      use std::os::windows::process::CommandExt as _;
      const CREATE_NO_WINDOW: u32 = 0x0800_0000;
      command.creation_flags(CREATE_NO_WINDOW);
   }
   command
}

/// Lets Soloist save the key. Goes through its input, because every program can
/// see the arguments of another one.
pub(super) fn save_key(exe: &Path, data: &Path, key: &str) -> Result<()> {
   fs::create_dir_all(data)?;
   let mut command = Command::new(exe);
   command
      .arg("setup-api-key")
      .arg("--data-dir")
      .arg(data)
      .stdin(Stdio::piped())
      .stdout(Stdio::null())
      .stderr(Stdio::null());
   let mut child = hidden(&mut command).spawn().context("could not start Soloist")?;
   if let Some(mut input) = child.stdin.take() {
      writeln!(input, "{key}")?;
   }
   let until = Instant::now() + KEY_TIMEOUT;
   while Instant::now() < until {
      if let Some(status) = child.try_wait()? {
         ensure!(status.success(), "Soloist didn't take the key: {status}");
         return Ok(());
      }
      sleep(Duration::from_millis(50));
   }
   let _ = child.kill();
   let _ = child.wait();
   bail!("Soloist didn't take the key in time")
}

pub(super) struct Process {
   child:          Child,
   is_key_refused: Arc<AtomicBool>,
   /// Windows ends everything in the job when it's closed, and it closes it when
   /// Discord ends, even after a crash.
   #[cfg(target_os = "windows")]
   _job:           win32job::Job,
}

impl Process {
   pub(super) fn start(exe: &Path, dir: &Path, volume: u8, sound: Sound, key: &str) -> Result<Self> {
      let data = dir.join("data");
      // From the last time, Soloist only removes it when it ends by itself.
      let _ = fs::remove_file(data.join(PORT_FILE));
      let mut command = Command::new(exe);
      command
         .args(["--device-name", DEVICE_NAME, "--ws", "127.0.0.1:0"])
         .args(["--initial-volume", &volume.to_string()])
         .args(["--cache-size", CACHE_MB])
         .args(options(sound))
         .arg("--data-dir")
         .arg(&data)
         .arg("--cache-dir")
         .arg(dir.join("cache"))
         .stdin(Stdio::null())
         .stdout(Stdio::piped())
         .stderr(Stdio::piped());
      #[cfg(target_os = "windows")]
      let job = job()?;
      let mut child = hidden(&mut command).spawn().context("could not start Soloist")?;
      #[cfg(target_os = "windows")]
      {
         use std::os::windows::io::AsRawHandle as _;
         if let Err(e) = job.assign_process(child.as_raw_handle() as isize) {
            // Better no music than music that can't be stopped.
            let _ = child.kill();
            return Err(e).context("could not tie Soloist to Discord");
         }
      }
      let is_key_refused = Arc::new(AtomicBool::new(false));
      if let Some(output) = child.stdout.take() {
         read_output(output, key.to_owned(), Arc::clone(&is_key_refused));
      }
      if let Some(output) = child.stderr.take() {
         read_output(output, key.to_owned(), Arc::clone(&is_key_refused));
      }
      Ok(Self {
         child,
         is_key_refused,
         #[cfg(target_os = "windows")]
         _job: job,
      })
   }

   /// Whether Spotify didn't accept the key. Soloist keeps running then.
   pub(super) fn is_key_refused(&self) -> bool {
      self.is_key_refused.load(Ordering::Relaxed)
   }

   /// `None` while it's still running.
   pub(super) fn ended(&mut self) -> Option<ExitStatus> {
      self.child.try_wait().ok().flatten()
   }
}

impl Drop for Process {
   fn drop(&mut self) {
      let _ = self.child.kill();
      let _ = self.child.wait();
   }
}

/// Only what was really chosen, so that nothing changes for everybody else.
fn options(sound: Sound) -> Vec<&'static str> {
   let mut options = Vec::new();
   if let Some(loudness) = sound.loudness {
      options.extend(["--volume-normalization", loudness.code()]);
   }
   if sound.is_exclusive {
      options.push("--exclusive");
   }
   options
}

#[cfg(target_os = "windows")]
fn job() -> Result<win32job::Job> {
   let mut limits = win32job::ExtendedLimitInfo::new();
   limits.limit_kill_on_job_close();
   win32job::Job::create_with_limit_info(&limits).context("could not create a job")
}

/// `None` as long as Soloist isn't ready.
pub(super) fn port(dir: &Path) -> Option<u16> {
   let file = dir.join("data").join(PORT_FILE);
   fs::read_to_string(file).ok()?.trim().parse().ok()
}

/// Soloist only says this in its output, not in its messages.
fn says_key_is_wrong(line: &str) -> bool {
   line.contains("login failed") && line.contains("API key")
}

/// People share their logs, so what they listen to stays out of it.
fn is_private(line: &str) -> bool {
   ["logged in as", "spotify:", "volume changed"].iter().any(|part| line.contains(part))
}

/// Puts what Soloist says into the log. Has to read everything, otherwise it
/// would stop once the pipe is full.
fn read_output(output: impl Read + Send + 'static, key: String, is_key_refused: Arc<AtomicBool>) {
   let read = move || {
      let lines = BufReader::new(output).split(b'\n').map_while(Result::ok);
      let mut left = MAX_LOG_LINES;
      for line in lines {
         let line = String::from_utf8_lossy(&line).replace(&key, "(key)");
         if says_key_is_wrong(&line) {
            is_key_refused.store(true, Ordering::Relaxed);
         }
         if left > 0 && !is_private(&line) {
            left -= 1;
            log::info!("spotify player: Soloist says: {}", line.trim_end());
         }
      }
   };
   let thread = std::thread::Builder::new()
      .name("phencord-spotify-log".to_owned())
      .spawn(read);
   if let Err(e) = thread {
      log::warn!("spotify player: could not read what Soloist says: {e}");
   }
}

#[cfg(test)]
mod tests {
   use super::{
      super::super::preferences::Loudness,
      *,
   };

   #[test]
   fn only_changes_the_sound_if_somebody_wants_to() {
      assert!(options(Sound::default()).is_empty());
      let sound = Sound {
         loudness:     Some(Loudness::Quiet),
         is_exclusive: true,
      };
      assert_eq!(options(sound), ["--volume-normalization", "quiet", "--exclusive"]);
   }

   #[test]
   fn notices_a_wrong_key() {
      let line = "2026-12-29 20:00:31.305: login failed: make sure the API key is valid";
      assert!(says_key_is_wrong(line));
      assert!(!says_key_is_wrong("waiting for login"));
   }

   #[test]
   fn keeps_songs_out_of_the_log() {
      assert!(is_private("20:03:41.561: playing spotify:track:1 \"One\" by \"Two\""));
      assert!(is_private("20:03:40.190: logged in as somebody"));
      assert!(!is_private("20:03:20.229: waiting for login"));
   }
}
