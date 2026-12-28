//! Sliders you can drag, and boxes that notice when the mouse is on them.
//! `hook.sh` adds this as a submodule of Phencord's `ui_tap::listen`, so it can
//! use the private helpers in there.
//!
//! Discord calls these listeners for the whole window, not only while the mouse
//! is on the element. That's why you can leave the slider while dragging it.

use std::{
   ffi::c_void,
   mem::{
      align_of,
      size_of,
   },
   panic::catch_unwind,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
};

use super::{
   ListenerVtbl,
   SYMS,
   app_propagate_off,
   decode_mouse_event,
   dispatch_action,
   is_hitbox_hovered,
   is_plugin_active,
   noop_drop,
   push_fat_ptr,
   snow::{
      hitbox_bounds,
      position_of,
   },
};
use crate::{
   plugins::{
      api::{
         DispatchPhase,
         MouseButton,
         UiAction,
      },
      spotify_player::parts::Drag,
   },
   ui_tap::alloc,
};

/// Which slider or box it is. Plain `Copy` data, Discord frees the `Box`.
#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
struct Target {
   plugin: usize,
   key:    u32,
   /// See [`Drag::knob`].
   knob:   f32,
}

/// The slider that is held right now, and what we last told the plugin. The
/// element itself is new every time Discord draws the panel.
static HELD: Mutex<Option<(Target, u64)>> = Mutex::new(None);
/// The box that the mouse is on.
static HOVERED: Mutex<Option<Target>> = Mutex::new(None);

/// Arguments of all of Discord's mouse listeners.
type Listener =
   unsafe extern "C" fn(*const Target, *const c_void, u8, *const c_void, *mut c_void, *mut c_void);

const fn vtable(call: Listener) -> ListenerVtbl {
   let call = call as *const c_void;
   ListenerVtbl {
      drop_in_place: noop_drop,
      size: size_of::<Target>(),
      align: align_of::<Target>(),
      call_once: call,
      call_mut: call,
      call,
   }
}

static DOWN: ListenerVtbl = vtable(on_down);
static MOVE: ListenerVtbl = vtable(on_move);
static UP: ListenerVtbl = vtable(on_up);
static HOVER: ListenerVtbl = vtable(on_hover);
static EXIT: ListenerVtbl = vtable(on_exit);

fn lock<T>(mutex: &'static Mutex<T>) -> MutexGuard<'static, T> {
   mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where the knob has to be so that its middle is at the mouse, 0 to 100.
fn percent(mouse_x: f32, [left, _, width, height]: [f32; 4], knob: f32) -> u64 {
   let knob = height * knob;
   let way = width - knob;
   if way <= 0.0 {
      return 0;
   }
   let done = (mouse_x - left - knob / 2.0) / way;
   (done * 100.0).round().clamp(0.0, 100.0) as u64
}

fn is_inside([x, y]: [f32; 2], [left, top, width, height]: [f32; 4]) -> bool {
   (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

fn tell_plugin(target: Target, arg: u64) {
   let action = UiAction {
      clicks: 1,
      trusted_pointer: true,
      ..UiAction::new(target.key, arg)
   };
   let _ = catch_unwind(|| dispatch_action(target.plugin, action));
}

unsafe extern "C" fn on_down(
   slider: *const Target,
   event: *const c_void,
   phase: u8,
   hitbox: *const c_void,
   window: *mut c_void,
   app: *mut c_void,
) {
   if phase != DispatchPhase::Bubble as u8
      || slider.is_null()
      || event.is_null()
      || hitbox.is_null()
      || window.is_null()
   {
      return;
   }
   // SAFETY: Discord passes the live `Box<Target>`, a live `MouseDownEvent` and
   // a live `Hitbox` and `Window`.
   let (slider, button, percent, is_hovered) = unsafe {
      (
         slider.read(),
         decode_mouse_event(event.cast()).2,
         percent(
            position_of(event)[0],
            hitbox_bounds(hitbox),
            slider.read().knob,
         ),
         is_hitbox_hovered(hitbox, window),
      )
   };
   if button != MouseButton::Left as u8 || !is_hovered || !is_plugin_active(slider.plugin) {
      return;
   }
   if let Some(off) = app_propagate_off().filter(|_| !app.is_null()) {
      // SAFETY: `app` is the live `&mut App` and `off` the verified offset of
      // `App::propagate_event`. Whatever is behind the slider gets no click.
      unsafe { *app.cast::<u8>().add(off) = 0 };
   }
   *lock(&HELD) = Some((slider, percent));
   tell_plugin(slider, percent);
}

unsafe extern "C" fn on_move(
   slider: *const Target,
   event: *const c_void,
   _phase: u8,
   hitbox: *const c_void,
   _window: *mut c_void,
   _app: *mut c_void,
) {
   if slider.is_null() || event.is_null() || hitbox.is_null() {
      return;
   }
   // SAFETY: Discord passes the live `Box<Target>`, a live `MouseMoveEvent` and
   // a live `Hitbox`.
   let (slider, percent) = unsafe {
      (
         slider.read(),
         percent(
            position_of(event)[0],
            hitbox_bounds(hitbox),
            slider.read().knob,
         ),
      )
   };
   let mut held = lock(&HELD);
   if !matches!(*held, Some((which, last)) if which == slider && last != percent) {
      return;
   }
   // We never hear about it if the slider was gone when the button went up.
   if !is_button_down() {
      *held = None;
      return;
   }
   *held = Some((slider, percent));
   drop(held);
   tell_plugin(slider, percent);
}

unsafe extern "C" fn on_up(
   _slider: *const Target,
   _event: *const c_void,
   _phase: u8,
   _hitbox: *const c_void,
   _window: *mut c_void,
   _app: *mut c_void,
) {
   *lock(&HELD) = None;
}

/// Doesn't ask Discord whether the box is hovered, because the button in it can
/// hide it from the mouse.
unsafe extern "C" fn on_hover(
   target: *const Target,
   event: *const c_void,
   _phase: u8,
   hitbox: *const c_void,
   _window: *mut c_void,
   _app: *mut c_void,
) {
   if target.is_null() || event.is_null() || hitbox.is_null() {
      return;
   }
   // SAFETY: Discord passes the live `Box<Target>`, a live `MouseMoveEvent` and
   // a live `Hitbox`.
   let (target, is_inside) = unsafe {
      (
         target.read(),
         is_inside(position_of(event), hitbox_bounds(hitbox)),
      )
   };
   // The slider has to stay while it's dragged, even if the mouse is elsewhere.
   set_hovered(target, is_inside || is_dragging());
}

/// The mouse left the window.
unsafe extern "C" fn on_exit(
   target: *const Target,
   _event: *const c_void,
   _phase: u8,
   _hitbox: *const c_void,
   _window: *mut c_void,
   _app: *mut c_void,
) {
   if !target.is_null() && !is_dragging() {
      // SAFETY: Discord passes the live `Box<Target>`.
      set_hovered(unsafe { target.read() }, false);
   }
}

fn is_dragging() -> bool {
   lock(&HELD).is_some() && is_button_down()
}

fn set_hovered(target: Target, is_hovered: bool) {
   let mut hovered = lock(&HOVERED);
   if (*hovered == Some(target)) == is_hovered {
      return;
   }
   *hovered = is_hovered.then_some(target);
   drop(hovered);
   tell_plugin(target, u64::from(is_hovered));
}

#[cfg(target_os = "windows")]
fn is_button_down() -> bool {
   #[link(name = "user32")]
   extern "system" {
      fn GetAsyncKeyState(key: i32) -> i16;
   }
   // The left and the right one, they can be swapped in the settings of
   // Windows. SAFETY: only reads the state of the button.
   [1, 2]
      .into_iter()
      .any(|key| unsafe { GetAsyncKeyState(key) } < 0)
}

#[cfg(not(target_os = "windows"))]
const fn is_button_down() -> bool {
   true
}

/// Makes the element a slider and lets it notice the mouse, see [`Drag`] and
/// `Panel::hover`.
///
/// # Safety
/// `inter` must be the live `Interactivity` of a `Div` not yet laid out.
pub(crate) unsafe fn attach_mouse(
   inter: *mut u8,
   plugin: usize,
   drag: Option<Drag>,
   hover: Option<u32>,
) {
   let Some(syms) = SYMS.get().filter(|syms| syms.hitbox_is_hovered.is_some()) else {
      return;
   };
   let moves = crate::ui_tap::mouse_move_vec_off();
   // SAFETY: same requirements as this function, the offsets are from the
   // running Discord.
   unsafe {
      if let Some(Drag { key, knob }) = drag {
         let target = Target { plugin, key, knob };
         attach(inter, syms.mouse_down_vec_off, &DOWN, target);
         attach(inter, moves, &MOVE, target);
         attach(inter, syms.mouse_up_vec_off, &UP, target);
      }
      if let Some(key) = hover {
         let target = Target {
            plugin,
            key,
            knob: 0.0,
         };
         attach(inter, moves, &HOVER, target);
         attach(inter, crate::ui_tap::mouse_exit_vec_off(), &EXIT, target);
      }
   }
}

/// # Safety
/// As [`attach_mouse`], and at `offset` is a `Vec` of mouse listeners.
unsafe fn attach(
   inter: *mut u8,
   offset: Option<usize>,
   vtable: &'static ListenerVtbl,
   target: Target,
) {
   let Some(offset) = offset else {
      return;
   };
   let Some(data) = alloc::box_value(target) else {
      return;
   };
   let listener = [data as usize, std::ptr::from_ref(vtable) as usize];
   // SAFETY: `inter + offset` is a valid `Vec<Box<dyn Fn>>`, on `true` it owns
   // `data`.
   if !unsafe { push_fat_ptr(inter.add(offset), listener) } {
      // SAFETY: `data` was just allocated like this and nothing else has it.
      unsafe { alloc::dealloc_bytes(data, size_of::<Target>(), align_of::<Target>()) };
   }
}

#[cfg(test)]
#[path = "mouse_tests.rs"]
mod tests;
