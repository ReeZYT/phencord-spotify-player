//! Shortcuts that Windows sends us no matter which program is in front. `hook.sh` adds
//! this as a submodule of Phencord's `ui_tap::listen`, because the rest of the plugin
//! has no `unsafe` code.
//!
//! Windows only sends them to the thread that has asked for them. So there is one that
//! does nothing else and sleeps until something happens.

use std::{
   ffi::c_void,
   ptr,
   sync::{
      Mutex,
      PoisonError,
      atomic::{
         AtomicBool,
         AtomicU32,
         Ordering,
      },
   },
};

use crate::plugins::spotify_player::{
   hotkeys::{
      on_hotkey,
      on_taken,
      repeats,
   },
   shortcuts::Keys,
};

const WM_HOTKEY: u32 = 0x0312;
const WM_CHANGED: u32 = 0x8000 + 0x0421; // WM_APP + 0x421
const PM_NOREMOVE: u32 = 0;
/// Otherwise Windows sends it again and again while the keys are held.
const MOD_NOREPEAT: u32 = 0x4000;

/// Windows' `MSG`.
#[repr(C)]
struct Message {
   window:  *mut c_void,
   message: u32,
   wparam:  usize,
   lparam:  isize,
   time:    u32,
   point:   [i32; 2],
}

// Phencord has its own type for the message.
#[allow(clashing_extern_declarations)]
#[link(name = "user32")]
unsafe extern "system" {
   fn RegisterHotKey(window: *mut c_void, id: i32, held: u32, key: u32) -> i32;
   fn UnregisterHotKey(window: *mut c_void, id: i32) -> i32;
   fn GetMessageW(message: *mut Message, window: *mut c_void, first: u32, last: u32) -> i32;
   fn PeekMessageW(message: *mut Message, window: *mut c_void, first: u32, last: u32, remove: u32) -> i32;
   fn PostThreadMessageW(thread: u32, message: u32, wparam: usize, lparam: isize) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
   fn GetCurrentThreadId() -> u32;
}

static WANTED: Mutex<Vec<Option<Keys>>> = Mutex::new(Vec::new());
/// Id of our thread, 0 until it's ready.
static THREAD: AtomicU32 = AtomicU32::new(0);

/// Replaces all shortcuts. The position is what [`on_hotkey`] gets.
pub(crate) fn set_hotkeys(wanted: Vec<Option<Keys>>) {
   static IS_STARTED: AtomicBool = AtomicBool::new(false);
   let is_needed = wanted.iter().any(Option::is_some);
   *WANTED.lock().unwrap_or_else(PoisonError::into_inner) = wanted;
   let thread = THREAD.load(Ordering::SeqCst);
   if thread != 0 {
      // SAFETY: has no requirements, it fails if the thread is gone.
      unsafe { PostThreadMessageW(thread, WM_CHANGED, 0, 0) };
   } else if is_needed && !IS_STARTED.swap(true, Ordering::SeqCst) {
      let thread = std::thread::Builder::new().name("phencord-spotify-keys".to_owned()).spawn(run);
      if let Err(e) = thread {
         log::warn!("spotify player: could not start the thread for shortcuts: {e}");
         IS_STARTED.store(false, Ordering::SeqCst);
      }
   }
}

fn run() {
   let mut message = Message {
      window:  ptr::null_mut(),
      message: 0,
      wparam:  0,
      lparam:  0,
      time:    0,
      point:   [0; 2],
   };
   // SAFETY: `message` lives for the call. Without this the thread couldn't get messages
   // yet.
   unsafe { PeekMessageW(&raw mut message, ptr::null_mut(), WM_CHANGED, WM_CHANGED, PM_NOREMOVE) };
   // SAFETY: has no requirements.
   THREAD.store(unsafe { GetCurrentThreadId() }, Ordering::SeqCst);
   let mut count = register(0);
   // SAFETY: as above, it waits until there is a message.
   while unsafe { GetMessageW(&raw mut message, ptr::null_mut(), 0, 0) } > 0 {
      match message.message {
         WM_HOTKEY => on_hotkey(message.wparam),
         WM_CHANGED => count = register(count),
         _ => {},
      }
   }
}

/// Takes the shortcuts that are wanted now instead of the last `count` ones. Returns how
/// many there are.
fn register(count: usize) -> usize {
   for index in 0..count {
      // SAFETY: has no requirements, it fails if we didn't get this one.
      unsafe { UnregisterHotKey(ptr::null_mut(), index as i32) };
   }
   let wanted = WANTED.lock().unwrap_or_else(PoisonError::into_inner).clone();
   let mut taken = Vec::new();
   for (index, keys) in wanted.iter().enumerate() {
      let Some(keys) = keys else {
         continue;
      };
      let held = u32::from(keys.held) | if repeats(index) { 0 } else { MOD_NOREPEAT };
      // SAFETY: without a window they belong to this thread.
      if unsafe { RegisterHotKey(ptr::null_mut(), index as i32, held, keys.key.into()) } == 0 {
         log::info!("spotify player: another program already has the shortcut {index}");
         taken.push(index);
      }
   }
   on_taken(taken);
   wanted.len()
}
