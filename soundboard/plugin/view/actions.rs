//! The numbers of all clicks, `on_ui_action` gets them.

use crate::plugins::spotify_player::{
   kit::SCROLL,
   scroll,
};

pub(in super::super) const OPEN: u32 = 700;
pub(in super::super) const CLOSE: u32 = 701;
pub(in super::super) const STOP: u32 = 702;
pub(in super::super) const SEEK: u32 = 703;
pub(in super::super) const LISTEN: u32 = 704;
pub(in super::super) const OWN_VOLUME: u32 = 705;
/// A slider was let go.
pub(in super::super) const VOLUME_CHOSEN: u32 = 706;
pub(in super::super) const RANDOM: u32 = 707;
pub(in super::super) const ADD: u32 = 708;
pub(in super::super) const NEW_FOLDER: u32 = 709;
pub(in super::super) const FOCUS: u32 = 710;
pub(in super::super) const CLEAR: u32 = 711;
/// A click into the field for a new name.
pub(in super::super) const NAME: u32 = 712;
/// A click on the title of the folder that is open.
pub(in super::super) const RENAME_OPENED: u32 = 713;
// The argument of these is the position of the sound in all sounds.
pub(in super::super) const PLAY: u32 = 720;
pub(in super::super) const FAVORITE: u32 = 721;
pub(in super::super) const SOUND_MENU: u32 = 722;
pub(in super::super) const STOP_SOUND: u32 = 723;
// The argument of these is the position of the list.
pub(in super::super) const OPEN_LIST: u32 = 730;
pub(in super::super) const FOLDER_MENU: u32 = 731;
// In the small windows.
pub(in super::super) const CLOSE_MENU: u32 = 740;
pub(in super::super) const PLAY_SECRETLY: u32 = 741;
pub(in super::super) const CHOOSE_FOLDER: u32 = 742;
/// The argument is 0 for no folder, or the position of the folder after it.
pub(in super::super) const MOVE_TO: u32 = 743;
pub(in super::super) const CHOOSE_KEYS: u32 = 744;
pub(in super::super) const REMOVE_KEYS: u32 = 745;
pub(in super::super) const RENAME: u32 = 746;
pub(in super::super) const DELETE: u32 = 747;
pub(in super::super) const EXPLORER: u32 = 748;
/// Every slider has its own key, the first sound has this one.
pub(super) const FIRST_SLIDER: u32 = 10_000;

/// Position of the sound that this slider belongs to.
pub(in super::super) fn slider_of(key: u32) -> Option<usize> {
   key.checked_sub(FIRST_SLIDER).map(|index| index as usize)
}

/// The list that this scrollbar belongs to, see `scroll`.
pub(in super::super) fn scrollbar_of(key: u32) -> Option<usize> {
   let area = key.checked_sub(SCROLL)? as usize;
   (scroll::BOARD_LISTS..=scroll::BOARD_SOUNDS).contains(&area).then_some(area)
}
