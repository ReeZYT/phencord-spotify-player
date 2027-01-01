//! Using the big player without a mouse. While it's open it gets every key, so
//! nothing behind it moves.
//!
//! - Tab and Shift+Tab go through everything that can be clicked
//! - up and down stay in a list
//! - left and right move the chosen bar, so the song or the volume
//! - Enter and Space click it
//!
//! If nothing is chosen, Space pauses the music and left and right jump in the
//! song. M always mutes it. `combos` has the same shortcuts as Spotify.

mod combos;
mod stops;
#[cfg(test)] mod tests;

use std::sync::{
   Mutex,
   PoisonError,
};

pub(super) use combos::{
   COMBOS,
   on_shortcut,
   on_side_button,
};
use stops::{
   collect,
   ring,
   row_of,
};

use super::{
   command_for,
   library,
   fields,
   overlay,
   popup,
   scroll,
   together,
   source::now_ms,
   view,
   worker::{
      self,
      Command,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
};

// Windows' numbers for the keys.
const TAB: usize = 0x09;
const ENTER: usize = 0x0D;
const ESCAPE: usize = 0x1B;
const SPACE: usize = 0x20;
const LEFT: usize = 0x25;
const UP: usize = 0x26;
const RIGHT: usize = 0x27;
const DOWN: usize = 0x28;
const M: usize = 0x4D;
const F11: usize = 0x7A;

/// One step of the bars.
const STEP_MS: u64 = 5_000;
const STEP_PERCENT: u8 = 5;

/// What would be clicked, `None` while the mouse is used.
static CHOSEN: Mutex<Option<UiAction>> = Mutex::new(None);

pub(super) fn chosen() -> Option<UiAction> {
   *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn choose(action: Option<UiAction>) {
   *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner) = action;
}

/// `is_held` means it's not the first message for this key. Returns whether nobody
/// else should get it.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn on_key(key: usize, has_shift: bool, is_held: bool) -> bool {
   if !overlay::is_big() {
      let is_closing = key == ESCAPE && popup::is_open();
      if is_closing {
         overlay::on_escape();
      }
      return is_closing;
   }
   let is_typing = fields::is_typing();
   match key {
      TAB => go(|stops, now| next(stops, now, has_shift)),
      F11 if is_held => {},
      F11 => click(view::FULL, 0),
      ENTER if fields::typing_with() == Some(view::ABOUT) && !is_held => click(view::SAVE_DETAILS, 0),
      // The one that has opened the field could still be held.
      ENTER if fields::is_renaming() && is_held => {},
      ENTER if fields::is_renaming() => {
         fields::leave_name();
         worker::redraw(true);
      },
      ESCAPE if fields::is_renaming() => overlay::on_escape(),
      // The text field needs all the other ones.
      _ if is_typing => return false,
      UP => go(|stops, now| neighbor(stops, now, true)),
      DOWN => go(|stops, now| neighbor(stops, now, false)),
      LEFT => step(false),
      RIGHT => step(true),
      // Holding it would click again and again, and confirm things.
      ENTER | SPACE | M if is_held => {},
      SPACE if chosen().is_none() => run(view::TOGGLE),
      M => run(view::MUTE),
      ENTER | SPACE => {
         if let Some(action) = chosen().filter(|action| !is_bar(*action)) {
            crate::plugins::call_on_ui_action(0, action);
            // Clicks take it away, but this one wasn't with the mouse.
            if overlay::is_big() && !fields::is_typing() {
               choose(Some(action));
            }
         }
      },
      ESCAPE => {
         overlay::on_escape();
      },
      _ => {},
   }
   true
}

/// The same as a click on this.
fn click(key: u32, arg: u64) {
   crate::plugins::call_on_ui_action(0, UiAction::new(key, arg));
}

/// The same as a click on this button at the bottom.
pub(super) fn run(key: u32) {
   if together::is_ended_by(key) {
      together::stop();
   }
   if let Some(command) = command_for(UiAction::new(key, 0)) {
      worker::send(command);
      worker::redraw(true);
   }
}

/// Bars are moved instead of clicked.
const fn is_bar(action: UiAction) -> bool {
   matches!(action.key, view::SEEK | view::VOLUME)
}

/// Moves the chosen bar, or the one of the song.
fn step(is_forward: bool) {
   let time = now_ms();
   let command = match chosen().map(|action| action.key) {
      Some(view::SEEK) | None => {
         worker::change(|now| {
            if !now.song().can_seek {
               return None;
            }
            let ms = now.position(time);
            let ms = if is_forward { ms + STEP_MS } else { ms.saturating_sub(STEP_MS) };
            let ms = ms.min(now.song().duration_ms);
            together::stop();
            now.seek(ms, time);
            Some(Command::Seek(ms))
         })
      },
      Some(view::VOLUME) => {
         change_volume(is_forward);
         None
      },
      _ => None,
   };
   if let Some(command) = command {
      worker::send(command);
      worker::redraw(true);
   }
}

/// One step louder or quieter.
pub(super) fn change_volume(is_louder: bool) {
   let command = worker::change(|now| {
      let percent = now.song().volume?;
      let percent = if is_louder {
         percent.saturating_add(STEP_PERCENT).min(100)
      } else {
         percent.saturating_sub(STEP_PERCENT)
      };
      now.set_volume(percent, now_ms()).map(Command::Volume)
   });
   if let Some(command) = command {
      worker::send(command);
      worker::redraw(true);
   }
}

fn go(find: impl Fn(&[UiAction], Option<UiAction>) -> Option<UiAction>) {
   let Some(ui) = overlay::content(true) else {
      return;
   };
   let mut stops = Vec::new();
   collect(&ui, &mut stops);
   // Some things have two buttons, it would never get past the second one.
   let mut known = Vec::new();
   stops.retain(|stop| {
      let is_new = !known.contains(stop);
      known.push(*stop);
      is_new
   });
   let now = fields::typing_with().map(|key| UiAction::new(key, 0)).or_else(chosen);
   let next = find(&stops, now);
   if let Some(action) = next {
      let is_field = fields::type_with(action.key);
      choose(Some(action).filter(|_| !is_field));
      if let Some((area, row)) = row_of(&ui, action) {
         scroll::reveal(area, row);
         library::load_more_at_end();
      }
      worker::redraw(true);
   }
}

/// The one after `now`, or before it with `back`. Starts over at the end.
fn next(stops: &[UiAction], now: Option<UiAction>, back: bool) -> Option<UiAction> {
   let count = stops.len();
   let now = now.and_then(|now| stops.iter().position(|&stop| stop == now));
   let index = match (now, back) {
      (Some(index), false) => index + 1,
      (Some(index), true) => index + count - 1,
      (None, false) => 0,
      (None, true) => count.checked_sub(1)?,
   };
   stops.get(index.checked_rem(count)?).copied()
}

/// The same kind of button one row further.
fn neighbor(stops: &[UiAction], now: Option<UiAction>, up: bool) -> Option<UiAction> {
   let Some(now) = now else {
      return next(stops, None, up);
   };
   // Not by their arguments, a sorted playlist has those in another order.
   let same: Vec<_> = stops.iter().filter(|stop| stop.key == now.key).collect();
   let index = same.iter().position(|&&stop| stop == now)?;
   let index = if up { index.checked_sub(1)? } else { index + 1 };
   same.get(index).map(|&&stop| stop)
}

/// Puts a line around the chosen button.
pub(super) fn mark(ui: Ui) -> Ui {
   match chosen() {
      Some(action) => ring(ui, action),
      None => ui,
   }
}
