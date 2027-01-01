//! Louder and quieter with the keys, and with the mouse wheel while the mouse is on the volume.

use std::sync::{
   Mutex,
   PoisonError,
   atomic::{
      AtomicBool,
      Ordering,
   },
};

use super::{
   library,
   overlay,
   popup,
   scroll,
   source::now_ms,
   worker::{
      self,
      Command,
   },
};

/// One press of a key, and one step of the wheel.
pub(super) const STEP_PERCENT: f32 = 5.0;

/// Whether the mouse is on the volume of the small player. Its slider is only there then.
static IS_HOVERED: AtomicBool = AtomicBool::new(false);
/// Touchpads and some wheels send small parts of a step, this is what is left of them.
static REST: Mutex<f32> = Mutex::new(0.0);

pub(super) fn hover(is_hovered: bool) {
   IS_HOVERED.store(is_hovered, Ordering::Relaxed);
}

/// Both players would react to the same slider otherwise.
pub(super) fn is_open() -> bool {
   IS_HOVERED.load(Ordering::Relaxed) && !library::is_open()
}

/// Whether the wheel is for the volume. Lists in small windows are on top of it.
fn is_below_mouse() -> bool {
   if popup::is_open() {
      return false;
   }
   if overlay::is_big() {
      return scroll::is_on(scroll::VOLUME);
   }
   // Nobody tells us if the whole player is gone while the mouse is on it.
   is_open() && crate::ui_tap::is_still_hovered()
}

/// Returns whether nobody else should get it.
pub(super) fn on_wheel(steps: f32) -> bool {
   let has_volume = || worker::current().is_some_and(|now| now.song().volume.is_some());
   if !is_below_mouse() || !has_volume() {
      *REST.lock().unwrap_or_else(PoisonError::into_inner) = 0.0;
      return false;
   }
   let whole = {
      let mut rest = REST.lock().unwrap_or_else(PoisonError::into_inner);
      // The other direction starts from the beginning.
      let sum = if *rest * steps < 0.0 { 0.0 } else { *rest } + steps * STEP_PERCENT;
      *rest = sum.fract();
      sum.trunc()
   };
   if whole != 0.0 {
      change(whole);
   }
   true
}

/// Louder if `percent` is positive.
pub(super) fn change(percent: f32) {
   let command = worker::change(|now| {
      let before = now.song().volume?;
      let volume = (f32::from(before) + percent).clamp(0.0, 100.0) as u8;
      if volume == before {
         return None;
      }
      now.set_volume(volume, now_ms()).map(Command::Volume)
   });
   if let Some(command) = command {
      worker::send(command);
      worker::redraw(true);
   }
}
