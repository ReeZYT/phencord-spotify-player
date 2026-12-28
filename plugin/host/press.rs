//! Presses on elements the player builds itself. Lives inside Phencord's
//! `ui_tap::listen`, so it reaches the private helpers there.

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

/// Reports a press with the left mouse button on an element to `plugin`, and
/// keeps it from what lies behind.
///
/// # Safety
/// `inter` must be the live `Interactivity` of a `Div` not yet laid out.
pub(crate) unsafe fn attach_press(inter: *mut u8, plugin: usize, action: UiAction) -> bool {
   let Some(syms) = SYMS.get() else {
      return false;
   };
   let mut press = UiMouseAction::new(MouseButton::Left, DispatchPhase::Bubble, action);
   press.stop_propagation = syms.app_propagate_off.is_some();
   // SAFETY: forwarded contract, `syms` belongs to the running Discord.
   unsafe { push_mouse(inter, syms, plugin, press, false) }
}
