//! Clicks on boxes. `hook.sh` adds this as a submodule of Phencord's
//! `ui_tap::listen`, so it can use the private helpers in there.

use super::{
   SYMS,
   push_mouse,
};
use crate::plugins::api::{
   DispatchPhase,
   MouseButton,
   UiAction,
   UiMouseAction,
};

/// Sends `action` to the plugin when the element is clicked with this button. Whatever is
/// behind it doesn't get the click.
///
/// # Safety
/// `inter` must be the live `Interactivity` of a `Div` not yet laid out.
pub(crate) unsafe fn attach_press(inter: *mut u8, plugin: usize, button: MouseButton, action: UiAction) -> bool {
   let Some(syms) = SYMS.get() else {
      return false;
   };
   let mut press = UiMouseAction::new(button, DispatchPhase::Bubble, action);
   press.stop_propagation = syms.app_propagate_off.is_some();
   // SAFETY: same requirements as this function, `syms` is from the running
   // Discord.
   unsafe { push_mouse(inter, syms, plugin, press, false) }
}

/// Whether this is Discord's normal window.
pub(crate) fn is_main_window(window: *mut std::ffi::c_void) -> bool {
   let main = super::super::refresh::MAIN_WINDOW.load(std::sync::atomic::Ordering::Acquire);
   main == window as usize
}
