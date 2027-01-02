//! The numbers of all clicks, `on_ui_action` gets them.

use crate::plugins::spotify_player::{
   kit::SCROLL,
   scroll,
};

pub(in super::super) const OPEN: u32 = 800;
pub(in super::super) const CLOSE: u32 = 801;
/// The argument is the position in `GAMES`.
pub(in super::super) const OPEN_GAME: u32 = 802;
/// The argument is the id of your preset.
pub(in super::super) const OPEN_OWN: u32 = 803;
pub(in super::super) const NEW: u32 = 804;
// The argument of these is the position in `Input::ALL`.
pub(in super::super) const FIELD: u32 = 805;
pub(in super::super) const CLEAR: u32 = 806;
/// The argument is the position in `Kind::ALL`.
pub(in super::super) const KIND: u32 = 807;
/// The argument is 1 if there should be one.
pub(in super::super) const TIMER: u32 = 808;
/// The argument is 1 if the button goes above the chat.
pub(in super::super) const ABOVE_CHAT: u32 = 809;
/// The argument is 1 if it should look like Medal.
pub(in super::super) const MEDAL: u32 = 815;
/// The argument is from `Change::number`.
pub(in super::super) const CHANGE: u32 = 816;
/// Shows in the preview what comes next.
pub(in super::super) const SKIP: u32 = 817;
/// The dots on what somebody plays, that's Discord's own button. The argument says which one.
pub(in super::super) const DOTS: u32 = 818;
/// The argument is the position in `Activity::modes` plus 1, and 0 is none of them.
pub(in super::super) const MODE: u32 = 819;
/// The argument is how many matches, 0 is without an end.
pub(in super::super) const MATCHES: u32 = 820;
/// The argument is how many people play together, 0 leaves it to the game.
pub(in super::super) const PEOPLE: u32 = 821;
/// The argument is 1 if nothing comes after the last match.
pub(in super::super) const AFTER: u32 = 822;
/// Plays all matches once more.
pub(in super::super) const AGAIN: u32 = 823;
/// Turns it off after the match that is going on, or not.
pub(in super::super) const LAST_MATCH: u32 = 824;
pub(in super::super) const ACTIVATE: u32 = 810;
pub(in super::super) const STOP: u32 = 811;
pub(in super::super) const SAVE: u32 = 812;
pub(in super::super) const RESET: u32 = 813;
pub(in super::super) const DELETE: u32 = 814;

/// The list that this scrollbar belongs to, see `scroll`.
pub(in super::super) fn scrollbar_of(key: u32) -> Option<usize> {
   let area = key.checked_sub(SCROLL)? as usize;
   matches!(area, scroll::RPC_PRESETS | scroll::RPC_FIELDS).then_some(area)
}
