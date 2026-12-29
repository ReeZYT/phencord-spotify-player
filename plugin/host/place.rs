//! Boxes that tell the plugin where they are, a part of `mouse`.

use std::{
   ffi::c_void,
   panic::catch_unwind,
   sync::Mutex,
};

use super::{
   DispatchPhase,
   ListenerVtbl,
   MouseButton,
   Target,
   decode_mouse_event,
   hitbox_bounds,
   is_hitbox_hovered,
   is_inside,
   is_plugin_active,
   lock,
   position_of,
   vtable,
};
use crate::plugins::spotify_player::on_mouse;

pub(super) static AREA: ListenerVtbl = vtable(on_area);
pub(super) static AREA_EXIT: ListenerVtbl = vtable(on_area_exit);
pub(super) static PRESS: ListenerVtbl = vtable(on_place);

/// Left, top, width and height of the last button that was pressed. For a right
/// click it's only the position of the mouse.
static PRESSED: Mutex<Option<[f32; 4]>> = Mutex::new(None);

/// Where the button is that was just clicked, `None` if it was the keyboard.
/// Only for boxes with `Panel::tells_place`.
pub(crate) fn take_pressed() -> Option<[f32; 4]> {
   lock(&PRESSED).take()
}

/// The mouse has moved, maybe over an [`Area`].
unsafe extern "C" fn on_area(
   target: *const Target,
   event: *const c_void,
   phase: u8,
   hitbox: *const c_void,
   _window: *mut c_void,
   _app: *mut c_void,
) {
   if phase != DispatchPhase::Bubble as u8 || target.is_null() || event.is_null() || hitbox.is_null() {
      return;
   }
   // SAFETY: Discord passes the live `Box<Target>`, a live `MouseMoveEvent` and
   // a live `Hitbox`.
   let (target, mouse, bounds) =
      unsafe { (target.read(), position_of(event), hitbox_bounds(hitbox)) };
   let [left, top, width, height] = bounds;
   let inside = is_inside(mouse, bounds).then(|| [mouse[0] - left, mouse[1] - top]);
   if is_plugin_active(target.plugin) {
      let _ = catch_unwind(|| on_mouse(target.key as usize, [width, height], inside, target.size));
   }
}

/// The mouse left the window.
unsafe extern "C" fn on_area_exit(
   target: *const Target,
   _event: *const c_void,
   _phase: u8,
   hitbox: *const c_void,
   _window: *mut c_void,
   _app: *mut c_void,
) {
   if target.is_null() || hitbox.is_null() {
      return;
   }
   // SAFETY: Discord passes the live `Box<Target>` and a live `Hitbox`.
   let (target, [_, _, width, height]) = unsafe { (target.read(), hitbox_bounds(hitbox)) };
   let _ = catch_unwind(|| on_mouse(target.key as usize, [width, height], None, target.size));
}

/// Runs before the button itself gets the click.
unsafe extern "C" fn on_place(
   _target: *const Target,
   event: *const c_void,
   phase: u8,
   hitbox: *const c_void,
   window: *mut c_void,
   _app: *mut c_void,
) {
   if phase != DispatchPhase::Capture as u8 || event.is_null() || hitbox.is_null() || window.is_null() {
      return;
   }
   // SAFETY: Discord passes a live `MouseDownEvent`, `Hitbox` and `Window`.
   unsafe {
      if is_hitbox_hovered(hitbox, window) {
         let is_right = decode_mouse_event(event.cast()).2 == MouseButton::Right as u8;
         let [x, y] = position_of(event);
         *lock(&PRESSED) = Some(if is_right { [x, y, 0.0, 0.0] } else { hitbox_bounds(hitbox) });
      }
   }
}
