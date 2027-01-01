//! Gets the keys and the mouse wheel for the big player before Discord does. `hook.sh` adds
//! this as a submodule of Phencord's `native_input::windows`.
//!
//! Discord looks for its shortcuts before a window gets the key. The chat behind
//! the big player would take Ctrl A, C and V, so the field never saw them. This
//! gives those messages another name, which Discord ignores and Phencord's window
//! hook turns back into a normal key.

use std::{
   ffi::c_void,
   ptr,
   sync::atomic::{
      AtomicBool,
      Ordering,
   },
};

use super::{
   ATTACHED_HWND,
   GetCurrentThreadId,
   GetKeyState,
   Msg,
   PostMessageW,
   WM_KEYDOWN,
   WM_SYSKEYDOWN,
   ensure_settings_open_for_key_event,
   has_any_focus,
};
use crate::plugins::spotify_player::{
   is_recording,
   knows_lists,
   on_recorded,
   on_shortcut,
   on_side_button,
   on_wheel,
   shortcuts::{
      self,
      Keys,
   },
   takes_keys,
};

const WM_OUR_KEY: u32 = 0x8000 + 0x0420; // WM_APP + 0x420
const WH_GETMESSAGE: i32 = 3;
const PM_REMOVE: usize = 1;
const WM_NULL: u32 = 0;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_MOUSEWHEEL: u32 = 0x020A;
// The buttons at the side of a mouse.
const WM_XBUTTONDOWN: u32 = 0x020B;
const WM_XBUTTONUP: u32 = 0x020C;
const WM_XBUTTONDBLCLK: u32 = 0x020D;
/// One step of a normal mouse wheel.
const WHEEL_DELTA: f32 = 120.0;
const VK_F4: usize = 0x73;

type HookProc = unsafe extern "system" fn(code: i32, wparam: usize, lparam: isize) -> isize;

#[link(name = "user32")]
unsafe extern "system" {
   fn SetWindowsHookExW(id: i32, proc: HookProc, module: *mut c_void, thread: u32) -> *mut c_void;
   fn GetCursorPos(point: *mut [i32; 2]) -> i32;
   fn ScreenToClient(window: *mut c_void, point: *mut [i32; 2]) -> i32;
   fn CallNextHookEx(hook: *mut c_void, code: i32, wparam: usize, lparam: isize) -> isize;
}

/// The normal message for one that was renamed, others stay as they are.
pub(super) const fn original(message: u32) -> u32 {
   if message == WM_OUR_KEY { WM_KEYDOWN } else { message }
}

/// Has to be called on the UI thread, only the first call does something.
pub(super) fn watch() {
   static IS_WATCHING: AtomicBool = AtomicBool::new(false);
   if IS_WATCHING.swap(true, Ordering::AcqRel) {
      return;
   }
   // SAFETY: `on_message` stays loaded as long as Discord runs.
   let hook = unsafe { SetWindowsHookExW(WH_GETMESSAGE, on_message, ptr::null_mut(), GetCurrentThreadId()) };
   if hook.is_null() {
      log::warn!("spotify player: shortcuts won't work in text fields");
   }
}

/// Windows calls this for every message that Discord is about to handle.
unsafe extern "system" fn on_message(code: i32, wparam: usize, lparam: isize) -> isize {
   if code == 0 && wparam == PM_REMOVE && lparam != 0 {
      // SAFETY: Windows passes the message here and allows changing it.
      let message = unsafe { &mut *(lparam as *mut Msg) };
      // Only that window turns the message back into a key.
      if message.hwnd as usize == ATTACHED_HWND.load(Ordering::Acquire) {
         message.message = new_name(message);
      }
   }
   // SAFETY: passes on exactly what we got, the first argument is ignored.
   unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
}

fn new_name(message: &Msg) -> u32 {
   if matches!(message.message, WM_KEYDOWN | WM_MOUSEWHEEL) && takes_keys() && !knows_lists() {
      pretend_to_move(message.hwnd);
   }
   match message.message {
      WM_KEYDOWN | WM_SYSKEYDOWN if is_recording() => {
         let is_held = message.lparam & (1 << 30) != 0;
         if !is_held {
            on_recorded(Keys {
               held: held_keys(),
               key:  message.wparam as u8,
            });
         }
         WM_NULL
      },
      WM_KEYDOWN | WM_SYSKEYDOWN if has_combo(message) => WM_NULL,
      WM_KEYDOWN if takes_keys() || (has_any_focus() && ensure_settings_open_for_key_event()) => WM_OUR_KEY,
      // Alt and an arrow would change the channel. Alt F4 still has to work.
      WM_SYSKEYDOWN if takes_keys() && message.wparam != VK_F4 => WM_NULL,
      name @ (WM_XBUTTONDOWN | WM_XBUTTONDBLCLK) => {
         if on_side_button(message.wparam >> 16 == 2) { WM_NULL } else { name }
      },
      // Discord would go back behind the big player.
      WM_XBUTTONUP if takes_keys() => WM_NULL,
      WM_MOUSEWHEEL => {
         let steps = f32::from((message.wparam >> 16) as i16) / WHEEL_DELTA;
         if on_wheel(steps) { WM_NULL } else { WM_MOUSEWHEEL }
      },
      name => name,
   }
}

/// Whether the big player has done something for Ctrl or Alt and this key.
fn has_combo(message: &Msg) -> bool {
   let held = held_keys();
   if !takes_keys() || held & (shortcuts::CTRL | shortcuts::ALT) == 0 {
      return false;
   }
   let keys = Keys {
      held,
      key: message.wparam as u8,
   };
   on_shortcut(keys, message.lparam & (1 << 30) != 0)
}

/// Ctrl, Alt and Shift as far as they are held right now.
fn held_keys() -> u8 {
   let keys = [(0x10, shortcuts::SHIFT), (0x11, shortcuts::CTRL), (0x12, shortcuts::ALT)];
   // SAFETY: has no requirements.
   let is_held = |key| unsafe { GetKeyState(key) } < 0;
   keys.into_iter().filter(|(key, _)| is_held(*key)).fold(0, |held, (_, bit)| held | bit)
}

/// The lists only know their size after the mouse has moved, see `scroll`.
fn pretend_to_move(window: *mut c_void) {
   let mut point = [0; 2];
   // SAFETY: `point` lives for both calls and is as large as a `POINT`, and
   // posting a message has no requirements.
   unsafe {
      if GetCursorPos(&raw mut point) != 0 && ScreenToClient(window, &raw mut point) != 0 {
         let [x, y] = point.map(|side| side as u16 as isize);
         PostMessageW(window, WM_MOUSEMOVE, 0, (y << 16) | x);
      }
   }
}
