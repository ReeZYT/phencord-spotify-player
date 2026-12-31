//! Keeps the mixer in Discord's voice program and gives it the sounds.

use std::{
   fs,
   io,
   path::PathBuf,
   ptr,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
      atomic::{
         AtomicBool,
         Ordering,
      },
   },
   thread,
   time::Duration,
};

use sha2::{
   Digest,
   Sha256,
};

use super::{
   board,
   files,
   inject::{
      load,
      voice_programs,
   },
   redraw,
   shared::{
      self,
      RATE,
      READY,
      STARTING,
      Shared,
      UNKNOWN_DISCORD,
   },
   status::{
      self,
      Status,
   },
   windows::{
      CreateFileMappingW,
      GetTickCount64,
      MapViewOfFile,
      Owned,
      UnmapViewOfFile,
      wide,
   },
};

/// `build.sh` builds it and `hook.sh` puts it here.
const MIXER: &[u8] = include_bytes!("mixer.dll");
const LOOK_AGAIN: Duration = Duration::from_secs(1);
/// If more than this waits, the program isn't listening. It's only a bit, so a sound
/// isn't late when you join a call.
const MAX_WAITING: usize = RATE / 5;

const READ_WRITE: u32 = 4;
const FILE_MAP_WRITE: u32 = 2;

/// The memory that we share with one program.
struct Memory {
   shared:   *const Shared,
   /// The name only exists as long as this is open.
   _mapping: Owned,
}

// SAFETY: `Shared` only has atomics, and the rest is only used to close it.
unsafe impl Send for Memory {}

impl Memory {
   fn new(process: u32) -> io::Result<Self> {
      let name = wide(&format!("Local\\phencord-soundboard-{process}"));
      let size = size_of::<Shared>();
      // SAFETY: `name` lives for the call, and Windows fills the memory with zeros.
      unsafe {
         let nowhere = usize::MAX as *mut _;
         let mapping = CreateFileMappingW(nowhere, ptr::null(), READ_WRITE, 0, size as u32, name.as_ptr());
         let mapping = Owned::new(mapping).ok_or_else(io::Error::last_os_error)?;
         let shared = MapViewOfFile(mapping.0, FILE_MAP_WRITE, 0, 0, size);
         if shared.is_null() {
            return Err(io::Error::last_os_error());
         }
         Ok(Self {
            shared: shared.cast(),
            _mapping: mapping,
         })
      }
   }

   fn shared(&self) -> &Shared {
      // SAFETY: it's there until `self` is dropped.
      unsafe { &*self.shared }
   }
}

impl Drop for Memory {
   fn drop(&mut self) {
      // SAFETY: nobody can use it after this.
      unsafe { UnmapViewOfFile(self.shared.cast()) };
   }
}

/// A program where voice runs.
struct Voice {
   process:     u32,
   /// `None` if the mixer couldn't be loaded, there's no second try then.
   memory:      Option<Memory>,
   /// How many blocks the microphone had when we looked last.
   blocks:      u32,
   last_status: u32,
}

static VOICES: Mutex<Vec<Voice>> = Mutex::new(Vec::new());
static IS_WANTED: AtomicBool = AtomicBool::new(false);

fn voices() -> MutexGuard<'static, Vec<Voice>> {
   VOICES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The mixer stays in Discord even if it's not wanted anymore, but it has nothing to do.
pub(super) fn set_wanted(is_wanted: bool) {
   static HAS_THREAD: AtomicBool = AtomicBool::new(false);
   IS_WANTED.store(is_wanted, Ordering::Relaxed);
   if !is_wanted || HAS_THREAD.swap(true, Ordering::Relaxed) {
      return;
   }
   if let Err(e) = thread::Builder::new().name("phencord-soundboard-voice".to_owned()).spawn(watch) {
      log::warn!("soundboard: can't look for Discord's voice program: {e}");
      HAS_THREAD.store(false, Ordering::Relaxed);
   }
}

/// Gives the next samples to the microphone.
/// `ahead` is how many samples have to be ready, for the start of something new.
pub(super) fn send(samples: &[f32], ahead: usize) {
   // SAFETY: has no requirements.
   let now = unsafe { GetTickCount64() };
   for memory in voices().iter().filter_map(|voice| voice.memory.as_ref()) {
      let shared = memory.shared();
      let waiting = shared.waiting();
      if waiting < MAX_WAITING {
         let missing = ahead.saturating_sub(waiting + samples.len());
         shared.write(&vec![0.0; missing], now);
         shared.write(samples, now);
      }
   }
}

fn watch() {
   loop {
      if IS_WANTED.load(Ordering::Relaxed) {
         let programs = voice_programs();
         let mut voices = voices();
         voices.retain(|voice| programs.contains(&voice.process));
         let new: Vec<_> = programs.into_iter().filter(|id| voices.iter().all(|voice| voice.process != *id)).collect();
         drop(voices);
         for process in new {
            let voice = join(process);
            self::voices().push(voice);
         }
         if status::set(look()) && board::is_open() {
            redraw();
         }
      }
      thread::sleep(LOOK_AGAIN);
   }
}

fn join(process: u32) -> Voice {
   let result = write_mixer().and_then(|path| {
      let memory = Memory::new(process)?;
      load(process, &path.to_string_lossy())?;
      Ok(memory)
   });
   match &result {
      Ok(_) => log::info!("soundboard: loaded the mixer into the program {process}"),
      Err(e) => log::warn!("soundboard: could not load the mixer into the program {process}: {e}"),
   }
   Voice {
      process,
      memory: result.ok(),
      blocks: 0,
      last_status: STARTING,
   }
}

/// The name says what is in it. An old one could still be in use.
fn write_mixer() -> io::Result<PathBuf> {
   let dir = files::dir().ok_or(io::ErrorKind::NotFound)?;
   let hash: String = Sha256::digest(MIXER).iter().take(8).map(|byte| format!("{byte:02x}")).collect();
   let path = dir.join(format!("mixer-{hash}.dll"));
   if fs::read(&path).is_ok_and(|saved| saved == MIXER) {
      return Ok(path);
   }
   fs::create_dir_all(&dir)?;
   for file in fs::read_dir(&dir)?.flatten() {
      if file.file_name().to_string_lossy().starts_with("mixer-") {
         let _ = fs::remove_file(file.path());
      }
   }
   fs::write(&path, MIXER)?;
   Ok(path)
}

/// Asks all mixers how it's going. The one with a call counts.
fn look() -> Status {
   let mut result = Status::NoCall;
   for voice in voices().iter_mut() {
      let Some(memory) = &voice.memory else {
         result = Status::Failed;
         continue;
      };
      let shared = memory.shared();
      let status = shared.status.load(Ordering::Acquire);
      if status != voice.last_status {
         voice.last_status = status;
         log::info!("soundboard: the mixer in the program {} says {}", voice.process, shared::name_of(status));
      }
      let blocks = shared.blocks.load(Ordering::Relaxed);
      let has_call = std::mem::replace(&mut voice.blocks, blocks) != blocks;
      match status {
         READY if has_call => {
            let is_muted = shared.muted.load(Ordering::Relaxed) != 0;
            return if is_muted { Status::Muted } else { Status::Ready };
         },
         READY | STARTING => {},
         UNKNOWN_DISCORD => result = Status::UnknownDiscord,
         _ => result = Status::Failed,
      }
   }
   result
}
