//! Shortcuts that work everywhere in Windows, also while a game is in front. You choose
//! them in your profile, `host/hotkeys` asks Windows for them.

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use super::{
   keyboard,
   language::say,
   preferences,
   view,
   worker,
};
use crate::plugins::api::UiAction;

/// What a shortcut can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shortcut {
   Toggle,
   Next,
   Previous,
   Louder,
   Quieter,
}

impl Shortcut {
   pub(super) const ALL: [Self; 5] = [Self::Toggle, Self::Next, Self::Previous, Self::Louder, Self::Quieter];

   pub(super) const fn name(self) -> &'static str {
      match self {
         Self::Toggle => "Play or pause",
         Self::Next => "Next song",
         Self::Previous => "Previous song",
         Self::Louder => "Louder",
         Self::Quieter => "Quieter",
      }
   }
}

// Windows' numbers for these.
pub(crate) const ALT: u8 = 1;
pub(crate) const CTRL: u8 = 2;
pub(crate) const SHIFT: u8 = 4;
const BACKSPACE: u8 = 0x08;
const ESCAPE: u8 = 0x1B;
const DELETE: u8 = 0x2E;

/// A key together with the ones that have to be held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Keys {
   pub(crate) held: u8,
   /// Windows' number of the key.
   pub(crate) key:  u8,
}

/// The same order as [`Shortcut::ALL`].
pub(super) type Chosen = [Option<Keys>; Shortcut::ALL.len()];

impl Keys {
   /// How it's saved, 0 is nothing.
   pub(super) fn from_number(number: u64) -> Option<Self> {
      let [key, held] = u16::try_from(number).ok()?.to_le_bytes();
      Some(Self { held, key }).filter(|keys| keys.problem().is_none())
   }

   pub(super) const fn number(self) -> u16 {
      u16::from_le_bytes([self.key, self.held])
   }

   /// Why it can't be used, `None` if it can.
   fn problem(self) -> Option<&'static str> {
      // F12 belongs to Windows.
      let is_free = matches!(self.key, 0x70..=0x7A | 0x7C..=0x87);
      if key_name(self.key).is_none() {
         Some("This key doesn't work, try another one")
      } else if !is_free && self.held & (ALT | CTRL) == 0 {
         // It would be gone in every other program otherwise.
         Some("Hold Ctrl or Alt as well, or take one of the F keys")
      } else {
         None
      }
   }

   /// Like `Ctrl + Alt + P`.
   pub(super) fn name(self) -> String {
      let held = [(CTRL, "Ctrl"), (ALT, "Alt"), (SHIFT, "Shift")];
      let held = held.into_iter().filter(|(key, _)| self.held & key != 0).map(|(_, name)| say(name).to_owned());
      held.chain(key_name(self.key)).collect::<Vec<_>>().join(" + ")
   }
}

/// `None` for keys that can't be used.
fn key_name(key: u8) -> Option<String> {
   let name = match key {
      b'0'..=b'9' | b'A'..=b'Z' => return Some(char::from(key).to_string()),
      0x60..=0x69 => return Some(format!("Num {}", key - 0x60)),
      0x70..=0x7A | 0x7C..=0x87 => return Some(format!("F{}", key - 0x6F)),
      0x20 => "Space",
      0x21 => "Page up",
      0x22 => "Page down",
      0x23 => "End",
      0x24 => "Home key",
      0x25 => "←",
      0x26 => "↑",
      0x27 => "→",
      0x28 => "↓",
      0x2D => "Insert",
      0x2E => "Delete",
      0x6A => "Num *",
      0x6B => "Num +",
      0x6D => "Num -",
      0x6E => "Num ,",
      0x6F => "Num /",
      0xBB => "+",
      0xBC => ",",
      0xBD => "-",
      0xBE => ".",
      _ => return None,
   };
   Some(say(name).to_owned())
}

struct State {
   /// Position of the one that waits for its keys.
   recording: Option<usize>,
   /// Why the last keys didn't work.
   problem:   Option<&'static str>,
   /// Positions of the ones that Windows didn't give us.
   taken:     Vec<usize>,
}

static STATE: Mutex<State> = Mutex::new(State {
   recording: None,
   problem:   None,
   taken:     Vec::new(),
});

fn state() -> MutexGuard<'static, State> {
   STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn is_recording() -> bool {
   state().recording.is_some()
}

/// What the profile says about this one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Status {
   Normal,
   Recording(Option<&'static str>),
   /// Another program has the same shortcut.
   Taken,
}

pub(super) fn status(index: usize) -> Status {
   let state = state();
   if state.recording == Some(index) {
      Status::Recording(state.problem)
   } else if state.taken.contains(&index) {
      Status::Taken
   } else {
      Status::Normal
   }
}

/// The next keys are for this one. A second click stops that again.
pub(super) fn record(index: usize) {
   let mut state = state();
   state.recording = Some(index).filter(|index| *index < Shortcut::ALL.len() && state.recording != Some(*index));
   state.problem = None;
   drop(state);
   apply();
}

pub(super) fn stop_recording() {
   if state().recording.take().is_some() {
      apply();
   }
}

/// A key was pressed while a shortcut waits for it.
#[cfg_attr(not(any(target_os = "windows", test)), allow(dead_code))]
pub(crate) fn on_recorded(keys: Keys) {
   let Some(index) = state().recording else {
      return;
   };
   let number = match keys {
      // Shift, Ctrl, Alt and the Windows keys, there is another one to come.
      Keys { key: 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5, .. } => return,
      Keys { held: 0, key: ESCAPE } => {
         stop_recording();
         worker::redraw(true);
         return;
      },
      Keys { held: 0, key: BACKSPACE | DELETE } => 0,
      keys if keys.problem().is_some() => {
         state().problem = keys.problem();
         worker::redraw(true);
         return;
      },
      keys => keys.number(),
   };
   crate::plugins::call_on_ui_action(0, choose(index, number));
}

/// The action that gives these keys to a shortcut, 0 takes them away.
pub(super) fn choose(index: usize, number: u16) -> UiAction {
   UiAction::new(view::SET_SHORTCUT, (index as u64) << 16 | u64::from(number))
}

/// Understands that action. The same keys can't do two things.
pub(super) fn change(chosen: &mut Chosen, arg: u64) {
   let keys = Keys::from_number(arg & 0xFFFF);
   for other in chosen.iter_mut().filter(|other| keys.is_some() && **other == keys) {
      *other = None;
   }
   if let Some(place) = chosen.get_mut((arg >> 16) as usize) {
      *place = keys;
   }
}

/// Tells Windows which shortcuts we want. None while one is chosen, or it would be
/// used instead.
pub(super) fn apply() {
   let is_recording = state().recording.is_some();
   let chosen = if is_recording { Chosen::default() } else { preferences::current().shortcuts };
   set(chosen);
}

/// For when the plugin is turned off.
pub(super) fn stop() {
   state().recording = None;
   set(Chosen::default());
}

fn set(chosen: Chosen) {
   #[cfg(all(target_os = "windows", not(test)))]
   crate::ui_tap::set_hotkeys(chosen.to_vec());
   #[cfg(not(all(target_os = "windows", not(test))))]
   let _ = chosen;
}

/// These are used by another program already.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn on_taken(taken: Vec<usize>) {
   let mut state = state();
   if state.taken != taken {
      state.taken = taken;
      drop(state);
      worker::redraw(true);
   }
}

/// The keys of the shortcut at this position were pressed.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn on_hotkey(index: usize) {
   match Shortcut::ALL.get(index) {
      Some(Shortcut::Toggle) => keyboard::run(view::TOGGLE),
      Some(Shortcut::Next) => keyboard::run(view::NEXT),
      Some(Shortcut::Previous) => keyboard::run(view::PREVIOUS),
      Some(Shortcut::Louder) => keyboard::change_volume(true),
      Some(Shortcut::Quieter) => keyboard::change_volume(false),
      None => {},
   }
}

/// Whether it does something again and again while the keys are held.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn repeats(index: usize) -> bool {
   matches!(Shortcut::ALL.get(index), Some(Shortcut::Louder | Shortcut::Quieter))
}

#[cfg(test)]
#[path = "shortcuts_tests.rs"]
mod tests;
