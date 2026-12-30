//! The small windows on top of everything else: the menu of a song, the picker that
//! asks for playlists, and the list of your devices. The small player has the last
//! two as well. This decides where they open.

use super::{
   library::{
      self,
      Corner,
      Target,
   },
   overlay,
   scroll,
   view,
   worker,
};
use crate::{
   native_input,
   plugins::api::UiAction,
};

/// Neither of them is higher than this, before Discord's zoom.
const HIGHEST: f32 = 500.0;
/// The menu is as large as this, together with some space.
const MENU: [f32; 2] = [256.0, 320.0];
const SPACE: f32 = 8.0;

/// Left, top, width and height in pixels.
type Place = [f32; 4];

/// Whether one of them is open.
pub(crate) fn is_open() -> bool {
   let is_menu = library::current().is_some_and(|shelf| shelf.menu.is_some());
   is_menu || library::is_picking() || library::is_choosing_device()
}

pub(super) fn close() {
   if library::is_picking() {
      overlay::type_or_not(false);
   }
   library::close_picker();
   library::close_menu();
   library::close_devices();
}

/// Next to the button that was clicked, `place` is where that is.
fn corner([left, top, width, height]: Place, is_at_bottom: bool) -> Corner {
   let zoom = scroll::zoom();
   let highest = HIGHEST * zoom;
   let is_mouse = width == 0.0;
   let (right, bottom) = if is_mouse {
      (left + MENU[0] * zoom, top + MENU[1] * zoom)
   } else if is_at_bottom {
      (left + width + 170.0 * zoom, top - SPACE)
   } else {
      (left - SPACE, top + height)
   };
   // It has to stay in the window.
   let edge = scroll::window().map(|size| size.map(|side| side * zoom - SPACE));
   let [right_edge, bottom_edge] = edge.unwrap_or([f32::MAX; 2]);
   Corner {
      left:   None,
      right:  right.min(right_edge),
      bottom: bottom.max(highest.min(bottom_edge)).min(bottom_edge),
   }
}

/// The same for the small player, that's always in the lower left corner of Discord.
fn above([left, top, ..]: Place) -> Corner {
   Corner {
      left:   Some(left),
      right:  0.0,
      bottom: top - SPACE,
   }
}

/// Returns `false` if the click is for something else. `place` is `None` for the
/// keyboard, then they open in the middle.
pub(super) fn on_action(action: UiAction, place: Option<Place>) -> bool {
   let at = |is_at_bottom| place.map(|place| corner(place, is_at_bottom));
   // The small player is at the bottom too, but on the left.
   let at_bottom = |is_at_bottom| if overlay::is_big() { at(is_at_bottom) } else { place.map(above) };
   let playing = worker::current();
   let playing = playing.as_ref().map(|now| now.song());
   // The song that plays has its buttons twice, only the lower ones are at the
   // bottom of the window.
   let is_at_bottom = action.arg == 0;
   match action.key {
      view::ADD => {
         library::pick_song(action.arg, at(false));
         type_in_picker();
      },
      view::ADD_PLAYING => {
         if let Some(song) = playing {
            library::pick_playing(song, at_bottom(is_at_bottom));
            type_in_picker();
         }
      },
      view::MENU => open_menu(Target::Shown(action.arg), at(false)),
      view::MENU_ITEM => open_menu(Target::Item(action.arg), at(false)),
      view::MENU_QUEUED => open_menu(Target::Queued(action.arg), at(false)),
      view::MENU_PLAYING => {
         if let Some(song) = playing {
            open_menu(Target::Playing(song), at(is_at_bottom));
         }
      },
      view::CHOOSE => {
         let choice = library::Choice::ALL.get(action.arg as usize);
         if let Some(link) = choice.and_then(|&choice| library::choose(choice)) {
            library::copied(native_input::copy_text(&link));
         }
         type_in_picker();
      },
      view::DEVICES => {
         overlay::type_or_not(false);
         library::open_devices(at_bottom(true));
      },
      view::MOVE_TO => library::choose_device(action.arg),
      view::CANCEL | view::CLOSE_MENU => close(),
      view::CHECK => library::toggle(action.arg),
      view::SAVE => {
         overlay::type_or_not(false);
         library::save();
      },
      view::CREATE => {
         overlay::type_or_not(false);
         library::create_list();
      },
      _ => return false,
   }
   true
}

fn open_menu(target: Target<'_>, corner: Option<Corner>) {
   overlay::type_or_not(false);
   library::open_menu(target, corner);
}

/// Its text field is ready right away.
fn type_in_picker() {
   if library::is_picking() {
      // The big player has other lists.
      if !overlay::is_big() {
         scroll::forget();
      }
      overlay::type_or_not(false);
      overlay::type_or_not(true);
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn opens_next_to_the_button() {
      let row = corner([900.0, 600.0, 28.0, 28.0], false);
      assert_eq!((row.right, row.bottom), (892.0, 628.0));
      // There has to be enough space above it.
      assert_eq!(corner([900.0, 100.0, 28.0, 28.0], false).bottom, HIGHEST);
      let mouse = corner([300.0, 400.0, 0.0, 0.0], false);
      assert_eq!((mouse.right, mouse.bottom), (556.0, 720.0));
      let bottom = corner([200.0, 800.0, 28.0, 28.0], true);
      assert_eq!(bottom.bottom, 792.0);
      let small = above([20.0, 800.0, 32.0, 32.0]);
      assert_eq!((small.left, small.bottom), (Some(20.0), 792.0));
   }
}
