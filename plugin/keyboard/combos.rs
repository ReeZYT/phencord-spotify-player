//! Shortcuts with Ctrl or Alt. They are the ones of the Spotify app and only work while the
//! big player is open, the ones that work everywhere are in `shortcuts`.

use super::{
   super::{
      fields,
      library::{
         self,
         Side,
      },
      overlay,
      popup,
      shortcuts::{
         ALT,
         CTRL,
         Keys,
         SHIFT,
      },
      view,
   },
   change_volume,
   click,
};

const LEFT: u8 = 0x25;
const UP: u8 = 0x26;
const RIGHT: u8 = 0x27;
const DOWN: u8 = 0x28;
const BOTH: u8 = ALT | SHIFT;

/// What the profile says about them, and the keys.
pub(in super::super) const COMBOS: [(&str, &str); 14] = [
   ("Search", "Ctrl + K"),
   ("Search in this playlist", "Ctrl + F"),
   ("Mark all songs", "Ctrl + A"),
   ("New playlist", "Ctrl + N"),
   ("Shuffle", "Ctrl + S"),
   ("Repeat", "Ctrl + R"),
   ("Previous or next song", "Ctrl + ← →"),
   ("Volume", "Ctrl + ↑ ↓"),
   ("Back and forward", "Alt + ← →"),
   ("Like the song that plays", "Alt + Shift + B"),
   ("Home, Liked Songs, library", "Alt + Shift + H, S, 0"),
   ("Playlists, podcasts, artists, albums", "Alt + Shift + 1 2 3 4"),
   ("Now playing, queue, lyrics", "Alt + Shift + J, Q, L"),
   ("Fullscreen", "F11"),
];

/// Returns whether it was one of ours. AltGr is Ctrl and Alt together, that's for typing.
pub(in super::super) fn on_shortcut(keys: Keys, is_held: bool) -> bool {
   if !overlay::is_big() {
      return false;
   }
   let is_typing = fields::is_typing();
   let Some(run) = action_of(keys, is_typing) else {
      return false;
   };
   let can_repeat = matches!(run, Run::Volume(_));
   if !is_held || can_repeat {
      run.run();
   }
   true
}

/// The buttons at the side of a mouse.
pub(in super::super) fn on_side_button(is_forward: bool) -> bool {
   let is_mine = overlay::is_big();
   if is_mine {
      Run::Travel(is_forward).run();
   }
   is_mine
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
   Click(u32, u64),
   Volume(bool),
   Travel(bool),
   MarkAll,
   Filter,
   /// What is on the right.
   Side(Side),
   Liked,
}

fn action_of(keys: Keys, is_typing: bool) -> Option<Run> {
   Some(match (keys.held, keys.key) {
      (CTRL, b'K' | b'L') => Run::Click(view::FOCUS, 0),
      (CTRL, b'F') => Run::Filter,
      // The text fields need these themselves.
      (CTRL, b'A' | LEFT | RIGHT) if is_typing => return None,
      (CTRL, b'A') => Run::MarkAll,
      (CTRL, b'N') => Run::Click(view::NEW_LIST, 0),
      (CTRL, b'S') => Run::Click(view::SHUFFLE, 0),
      (CTRL, b'R') => Run::Click(view::REPEAT, 0),
      (CTRL, LEFT) => Run::Click(view::PREVIOUS, 0),
      (CTRL, RIGHT) => Run::Click(view::NEXT, 0),
      (CTRL, UP) => Run::Volume(true),
      (CTRL, DOWN) => Run::Volume(false),
      (ALT, LEFT) => Run::Travel(false),
      (ALT, RIGHT) => Run::Travel(true),
      (BOTH, b'B') => Run::Click(view::LIKE, 0),
      (BOTH, b'H') => Run::Click(view::HOME, 0),
      (BOTH, b'0') => Run::Click(view::LIBRARY, 0),
      // Positions in `Filter::OWN`.
      (BOTH, b'1') => Run::Click(view::OWN_FILTER, 0),
      (BOTH, b'2') => Run::Click(view::OWN_FILTER, 3),
      (BOTH, b'3') => Run::Click(view::OWN_FILTER, 2),
      (BOTH, b'4') => Run::Click(view::OWN_FILTER, 1),
      (BOTH, b'S') => Run::Liked,
      (BOTH, b'J') => Run::Side(Side::Playing),
      (BOTH, b'Q') => Run::Side(Side::Queue),
      (BOTH, b'L') => Run::Side(Side::Lyrics),
      _ => return None,
   })
}

impl Run {
   fn run(self) {
      popup::close();
      match self {
         Self::Click(key, arg) => click(key, arg),
         Self::Volume(is_louder) => change_volume(is_louder),
         Self::Travel(is_forward) => click(if is_forward { view::FORWARD } else { view::BACK }, 0),
         Self::MarkAll => {
            library::mark_all();
            super::worker::redraw(true);
         },
         Self::Filter => {
            let can_filter = library::current().is_some_and(|shelf| shelf.can_sort());
            click(if can_filter { view::FILTER } else { view::FOCUS }, 0);
         },
         Self::Side(side) => {
            if let Some(index) = Side::ALL.iter().position(|other| *other == side) {
               click(view::SIDE + index as u32, 0);
            }
         },
         Self::Liked => {
            fields::type_or_not(false);
            library::open_liked();
            super::worker::redraw(true);
         },
      }
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn keys(held: u8, key: u8) -> Keys {
      Keys { held, key }
   }

   #[test]
   fn knows_the_shortcuts_of_spotify() {
      assert_eq!(action_of(keys(CTRL, b'K'), true), Some(Run::Click(view::FOCUS, 0)));
      assert_eq!(action_of(keys(CTRL, b'A'), false), Some(Run::MarkAll));
      assert_eq!(action_of(keys(BOTH, b'Q'), false), Some(Run::Side(Side::Queue)));
      // Ctrl and A marks the text while somebody types, and AltGr and Q is an @ there.
      assert_eq!(action_of(keys(CTRL, b'A'), true), None);
      assert_eq!(action_of(keys(CTRL | ALT, b'K'), true), None);
      assert_eq!(action_of(keys(CTRL, b'V'), true), None);
   }

   #[test]
   fn only_while_the_big_player_is_open() {
      let _lock = super::super::super::tests::lock();
      library::stop();
      assert!(!on_shortcut(keys(CTRL, b'K'), false) && !on_side_button(false));
      library::show_for_tests(library::Shelf::empty());
      assert!(on_shortcut(keys(CTRL, b'K'), true) && on_side_button(false));
      library::stop();
   }
}
