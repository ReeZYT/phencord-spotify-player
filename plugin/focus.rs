//! Which of our windows gets the keys and the mouse wheel. Better CustomRPC and the soundboard
//! are on top of everything while they are open, otherwise the player decides.

use super::{
   fields,
   keyboard,
   overlay,
   scroll,
   shortcuts::{
      self,
      Keys,
   },
   volume,
};
use crate::plugins::{
   better_rpc,
   soundboard,
};

const BOARD: [usize; 2] = [scroll::BOARD_LISTS, scroll::BOARD_SOUNDS];
const RPC: [usize; 2] = [scroll::RPC_PRESETS, scroll::RPC_FIELDS];

/// Whether the keys and the mouse wheel are for one of our windows.
pub(crate) fn takes_keys() -> bool {
   better_rpc::has_window() || soundboard::has_window() || overlay::takes_keys()
}

/// For the arguments see [`keyboard::on_key`].
pub(crate) fn on_key(key: usize, has_shift: bool, is_held: bool) -> bool {
   if better_rpc::has_window() {
      return better_rpc::on_key(key, has_shift, is_held);
   }
   if soundboard::has_window() {
      return soundboard::on_key(key, is_held);
   }
   keyboard::on_key(key, has_shift, is_held)
}

/// Ctrl or Alt together with another key, for the arguments see [`keyboard::on_shortcut`].
pub(crate) fn on_shortcut(keys: Keys, is_held: bool) -> bool {
   !better_rpc::has_window() && !soundboard::has_window() && keyboard::on_shortcut(keys, is_held)
}

/// The buttons at the side of a mouse go back and forward. Returns whether nobody else
/// should get them.
pub(crate) fn on_side_button(is_forward: bool) -> bool {
   better_rpc::has_window() || soundboard::has_window() || keyboard::on_side_button(is_forward)
}

/// Something was typed into a text field.
pub(crate) fn on_typed() {
   if better_rpc::has_window() {
      better_rpc::on_typed();
   } else if soundboard::has_window() {
      soundboard::on_typed();
   } else {
      fields::on_typed();
   }
}

/// Nobody uses a text field anymore.
pub(super) fn stopped_typing() {
   if better_rpc::has_window() {
      better_rpc::stopped_typing();
   } else if soundboard::has_window() {
      soundboard::leave_name();
   } else {
      fields::leave_name();
   }
}

/// Returns whether nobody else should get it.
pub(crate) fn on_wheel(steps: f32) -> bool {
   if better_rpc::has_window() {
      return scroll::on_other_wheel(&RPC, steps);
   }
   if soundboard::has_window() {
      return scroll::on_other_wheel(&BOARD, steps);
   }
   volume::on_wheel(steps) || overlay::on_wheel(steps)
}

/// Whether we know the size of the lists already.
pub(crate) fn knows_lists() -> bool {
   if better_rpc::has_window() {
      scroll::knows(&RPC)
   } else if soundboard::has_window() {
      scroll::knows(&BOARD)
   } else {
      scroll::is_ready()
   }
}

/// Whether the next keys are for a shortcut that somebody chooses.
pub(crate) fn is_recording() -> bool {
   shortcuts::is_recording() || soundboard::is_recording()
}

pub(crate) fn on_recorded(keys: Keys) {
   if soundboard::is_recording() {
      soundboard::on_recorded(keys);
   } else {
      shortcuts::on_recorded(keys);
   }
}
