//! The small windows on top of everything else: the menus of songs and playlists, the
//! picker that asks for playlists, and the list of your devices. The small player has the last
//! two as well. This decides where they open.

use super::{
   library::{
      self,
      Corner,
      Item,
      ListTarget,
      Step,
      Target,
   },
   fields,
   overlay,
   scroll,
   view,
   worker,
};
use crate::{
   native_input,
   plugins::api::UiAction,
};

/// None of them is higher than this, before Discord's zoom.
const HIGHEST: f32 = 500.0;
const SPACE: f32 = 8.0;

/// Left, top, width and height in pixels.
type Place = [f32; 4];

/// Whether one of them is open.
pub(crate) fn is_open() -> bool {
   let is_menu = library::current().is_some_and(|shelf| shelf.menu.is_some() || shelf.dialog.is_some());
   is_menu || library::is_picking() || library::is_choosing_device()
}

pub(super) fn close() {
   if library::is_picking() || fields::typing_with() == Some(view::ABOUT) {
      fields::type_or_not(false);
   }
   library::close_dialog();
   library::close_picker();
   library::close_menu();
   library::close_devices();
}

/// Which side of the button it opens at.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
   Left,
   Above,
   Below,
}

/// Next to the button that was clicked, `place` is where that is. `highest` is how high
/// the window can be.
fn corner([left, top, width, height]: Place, side: Side, highest: f32) -> Corner {
   let zoom = scroll::zoom();
   let highest = highest * zoom;
   let is_mouse = width == 0.0;
   let (right, bottom) = match side {
      _ if is_mouse => (left + view::MENU_WIDTH * zoom, top + highest),
      Side::Above => (left + width + 170.0 * zoom, top - SPACE),
      Side::Left => (left - SPACE, top + height),
      Side::Below => (left + width, top + height + SPACE + highest),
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

/// For the soundboard, `highest` is how high the window is.
pub(crate) fn beside(place: Option<Place>, highest: f32) -> Option<Corner> {
   place.map(|place| corner(place, Side::Left, highest))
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
   let side = |is_at_bottom| if is_at_bottom { Side::Above } else { Side::Left };
   let at = |is_at_bottom| place.map(|place| corner(place, side(is_at_bottom), HIGHEST));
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
      view::MENU => open_menu(Target::Shown(action.arg), place, Side::Left),
      view::MENU_ITEM => {
         let item = library::current().and_then(|shelf| shelf.item(action.arg).cloned());
         if matches!(item, Some(Item::List(_))) {
            open_dialog(Step::Menu, ListTarget::Item(action.arg), place);
         } else {
            open_menu(Target::Item(action.arg), place, Side::Left);
         }
      },
      view::MENU_QUEUED => open_menu(Target::Queued(action.arg), place, Side::Left),
      view::MENU_PLAYING => {
         if let Some(song) = playing {
            open_menu(Target::Playing(song), place, side(is_at_bottom));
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
         fields::type_or_not(false);
         library::open_devices(at_bottom(true));
      },
      view::MOVE_TO => library::choose_device(action.arg),
      view::SORT => open_dialog(Step::Sort, ListTarget::Opened, place),
      view::SORT_BY => library::sort_by(action.arg),
      view::OWN_SORT => open_dialog(Step::SortOwn, ListTarget::Opened, place),
      view::OWN_SORT_BY => library::sort_own(action.arg),
      // 0 is the opened playlist, the others are on the left.
      view::LIST_MENU => {
         let target = action.arg.checked_sub(1).map_or(ListTarget::Opened, ListTarget::Own);
         open_dialog(Step::Menu, target, place);
      },
      view::LIST_MENU_FOUND => open_dialog(Step::Menu, ListTarget::Found(action.arg), place),
      view::CHOOSE_LIST => {
         let choice = library::ListChoice::ALL.get(action.arg as usize);
         if let Some(link) = choice.and_then(|&choice| library::choose_for_list(choice)) {
            library::copied(native_input::copy_text(&link));
         }
      },
      view::DETAILS => {
         fields::type_or_not(false);
         library::change_details();
      },
      view::ABOUT => {
         fields::type_with(view::ABOUT);
      },
      view::VISIBILITY => library::choose_visibility(action.arg == 1),
      view::COVER => library::paint(),
      view::SAVE_DETAILS => {
         fields::type_or_not(false);
         library::save_details();
      },
      view::RENAME | view::NAME => fields::type_name(),
      view::DELETE => library::ask(),
      view::CONFIRM => library::confirm(),
      view::CANCEL | view::CLOSE_MENU => close(),
      view::CHECK => library::toggle(action.arg),
      view::SAVE => {
         fields::type_or_not(false);
         library::save();
      },
      view::CREATE => {
         fields::type_or_not(false);
         library::create_list();
      },
      _ => return false,
   }
   true
}

fn open_menu(target: Target<'_>, place: Option<Place>, side: Side) {
   fields::type_or_not(false);
   library::open_menu(target, |rows| place.map(|place| corner(place, side, view::menu_height(rows))));
}

fn open_dialog(step: Step, target: ListTarget, place: Option<Place>) {
   fields::type_or_not(false);
   library::open_dialog(step, target, |rows| {
      place.map(|place| corner(place, Side::Below, view::menu_height(rows)))
   });
}

/// Its text field is ready right away.
fn type_in_picker() {
   if library::is_picking() {
      // The big player has other lists.
      if !overlay::is_big() {
         scroll::forget();
      }
      fields::type_or_not(false);
      fields::type_or_not(true);
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn opens_next_to_the_button() {
      let row = corner([900.0, 600.0, 28.0, 28.0], Side::Left, HIGHEST);
      assert_eq!((row.right, row.bottom), (892.0, 628.0));
      // There has to be enough space above it.
      assert_eq!(corner([900.0, 100.0, 28.0, 28.0], Side::Left, HIGHEST).bottom, HIGHEST);
      let mouse = corner([300.0, 400.0, 0.0, 0.0], Side::Left, 90.0);
      assert_eq!((mouse.right, mouse.bottom), (300.0 + view::MENU_WIDTH, 490.0));
      let bottom = corner([200.0, 800.0, 28.0, 28.0], Side::Above, HIGHEST);
      assert_eq!(bottom.bottom, 792.0);
      let below = corner([700.0, 200.0, 100.0, 32.0], Side::Below, 90.0);
      assert_eq!((below.right, below.bottom), (800.0, 330.0));
      let small = above([20.0, 800.0, 32.0, 32.0]);
      assert_eq!((small.left, small.bottom), (Some(20.0), 792.0));
   }
}
