//! Puts the big player, the soundboard and Better CustomRPC over everything else in Discord. `hook.sh` adds this as a
//! submodule of Phencord's `settings::detours`, so it can use the private
//! helpers in there. Phencord shows its own windows the same way, but only while
//! the settings are open.

use std::{
   ffi::c_void,
   mem::MaybeUninit,
   panic::catch_unwind,
};

use super::{
   super::{
      MODAL_DEFERRED_PRIORITY,
      OVERLAY_DEFERRED_INTO_ANY,
      OVERLAY_GROW_ONE,
      OVERLAY_MARK_MODAL,
      OVERLAY_VEC_PUSH,
      OVERLAY_WITH_LAYER_PRIORITY,
      RawDeferred,
      RawVecAnyElement,
      splice::push_overlay_elem,
   },
   RawAnyElement,
};
use crate::plugins::{
   api::Ui,
   better_rpc,
   soundboard,
   spotify_player,
};

/// Places in Phencord's list of plugins, `hook.sh` puts us first.
const PLAYER: usize = 0;
const SOUNDBOARD: usize = 1;
const BETTER_RPC: usize = 3;

/// Adds our windows to the layers of this one. Returns whether there are any,
/// Phencord doesn't have to look for its own windows then.
///
/// # Safety
/// `layers` must be the live list that Discord just made for `window`, or null.
pub(super) unsafe fn add(layers: *mut RawVecAnyElement, window: *mut c_void) -> bool {
   let (has_player, has_soundboard) = (spotify_player::has_window(), soundboard::has_window());
   let has_rpc = better_rpc::has_window();
   if layers.is_null() || !(has_player || has_soundboard || has_rpc) {
      return false;
   }
   // Popped out calls and so on have layers as well.
   if !crate::ui_tap::is_main_window(window) {
      return true;
   }
   #[cfg(all(target_os = "windows", not(test)))]
   if let Some(size) = window_size() {
      spotify_player::on_window(size);
   }
   // SAFETY: `layers` is live, see above.
   if has_player && !unsafe { draw(layers, PLAYER, spotify_player::big) } {
      log::warn!("spotify player: could not draw it over Discord");
      spotify_player::give_up();
   }
   // SAFETY: the same.
   if has_soundboard && !unsafe { draw(layers, SOUNDBOARD, soundboard::draw_window) } {
      log::warn!("soundboard: could not draw it over Discord");
      soundboard::give_up();
   }
   // SAFETY: the same.
   if has_rpc && !unsafe { draw(layers, BETTER_RPC, better_rpc::draw_window) } {
      log::warn!("better rpc: could not draw it over Discord");
      better_rpc::give_up();
   }
   true
}

/// Width and height of Discord's window, in the pixels that Discord uses.
#[cfg(all(target_os = "windows", not(test)))]
fn window_size() -> Option<[f32; 2]> {
   #[link(name = "user32")]
   unsafe extern "system" {
      fn GetClientRect(window: *mut c_void, rect: *mut [i32; 4]) -> i32;
      fn GetDpiForWindow(window: *mut c_void) -> u32;
   }
   const NORMAL_DPI: f32 = 96.0;
   let window = crate::native_input::attached_hwnd();
   let mut rect = [0; 4];
   // SAFETY: `rect` is as large as a `RECT`. Both fail if it's not a window.
   let dpi = unsafe {
      if window.is_null() || GetClientRect(window, &raw mut rect) == 0 {
         return None;
      }
      GetDpiForWindow(window)
   };
   let [_, _, width, height] = rect.map(|side| side as f32 * NORMAL_DPI / dpi as f32);
   (dpi > 0 && width > 0.0).then_some([width, height])
}

/// Returns whether it worked.
///
/// # Safety
/// `layers` must be the live list that Discord just made.
unsafe fn draw(layers: *mut RawVecAnyElement, plugin: usize, window: fn() -> Option<Ui>) -> bool {
   let Some(into_any) = OVERLAY_DEFERRED_INTO_ANY.get() else {
      return false;
   };
   if OVERLAY_VEC_PUSH.get().is_none() && OVERLAY_GROW_ONE.get().is_none() {
      return false;
   }
   let element = catch_unwind(|| crate::gpui::build_ui(&window()?, plugin));
   let Ok(Some(mut element)) = element else {
      return false;
   };
   // SAFETY: the same calls as in `overlay_detour`. Each one takes the element
   // and writes a new one.
   unsafe {
      if let Some(mark) = OVERLAY_MARK_MODAL.get() {
         let mut marked = MaybeUninit::<RawAnyElement>::zeroed();
         mark(marked.as_mut_ptr(), 1, &raw mut element);
         element = marked.assume_init();
      }
      if let Some(with_priority) = OVERLAY_WITH_LAYER_PRIORITY.get() {
         let mut raised = MaybeUninit::<RawAnyElement>::zeroed();
         with_priority(raised.as_mut_ptr(), MODAL_DEFERRED_PRIORITY + 1, &raw mut element);
         element = raised.assume_init();
      }
      let mut deferred = RawDeferred {
         child:    element,
         priority: MODAL_DEFERRED_PRIORITY,
      };
      let mut layer = MaybeUninit::<RawAnyElement>::zeroed();
      into_any(layer.as_mut_ptr(), &raw mut deferred);
      push_overlay_elem(layers, layer.assume_init());
   }
   true
}
