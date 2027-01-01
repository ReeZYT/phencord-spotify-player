//! The text fields of the big player. Phencord only has one for us, `library` knows which
//! of them it is right now and gets what was typed.

use super::{
   caret,
   library::{
      self,
      Field,
   },
   overlay,
   view,
   worker,
};
use crate::native_input::{
   self,
   InputField,
};

const FIELD: InputField = InputField::SpotifySearch;

/// What the used field looks like, with the text of `shelf`.
pub(super) fn typing(shelf: &library::Shelf) -> view::Typing {
   let has_focus = is_typing();
   view::Typing {
      text: native_input::display_value(FIELD, shelf.typed()),
      has_focus,
      all_selected: has_focus && native_input::is_select_all(FIELD),
   }
}

pub(super) fn is_typing() -> bool {
   native_input::is_focused(FIELD)
}

/// Whether the keys go to the search field.
pub(super) fn type_or_not(is_typing: bool) {
   if is_typing {
      focus();
   } else {
      blur();
   }
}

fn focus() {
   if let Some(shelf) = library::last_shown().filter(|_| overlay::takes_keys()) {
      native_input::focus(FIELD, shelf.typed());
      library::show_recent();
      caret::show();
   }
}

/// Lets somebody type into this one. All of them are the same one for Phencord.
pub(super) fn type_in(field: Field) {
   leave_name();
   if library::type_in(field) {
      blur();
   }
   focus();
}

/// Turns the name of the playlist into a text field.
pub(super) fn type_name() {
   if !is_renaming() {
      blur();
      library::change_name();
   }
   if is_renaming() {
      focus();
   }
}

pub(super) fn is_renaming() -> bool {
   library::current().is_some_and(|shelf| shelf.field() == Field::Name)
}

/// The new name is saved as soon as somebody does something else.
pub(super) fn leave_name() {
   if is_renaming() {
      blur();
      library::save_name();
   }
}

/// The button that has the keys goes there, returns `false` if it isn't a text field.
pub(super) fn type_with(key: u32) -> bool {
   match key {
      view::FOCUS => type_in(Field::Search),
      view::FILTER => type_in(Field::Songs),
      view::LIBRARY => type_in(Field::Library),
      view::ABOUT => type_in(Field::About),
      _ => {
         leave_name();
         blur();
         return false;
      },
   }
   true
}

/// See [`type_with`], `None` if nobody is typing.
pub(super) fn typing_with() -> Option<u32> {
   let shelf = library::last_shown().filter(|_| is_typing())?;
   Some(match shelf.field() {
      Field::Songs => view::FILTER,
      Field::Library => view::LIBRARY,
      Field::About => view::ABOUT,
      Field::Name => view::NAME,
      Field::Search | Field::Picker => view::FOCUS,
   })
}

/// As if somebody had typed this.
pub(super) fn search_for(words: &str) {
   library::type_in(Field::Search);
   library::search(words);
   native_input::clear_field_if_focused(FIELD, words);
   native_input::focus(FIELD, words);
   caret::show();
}

/// `is_typing` says whether somebody wants to type something else then.
pub(super) fn empty_search(is_typing: bool) {
   library::type_in(Field::Search);
   empty_field();
   type_or_not(is_typing);
}

pub(super) fn empty_field() {
   library::search("");
   native_input::clear_field_if_focused(FIELD, "");
}

pub(super) fn blur() {
   if is_typing() {
      native_input::blur();
   }
}

/// A key was pressed in one of Phencord's text fields.
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))]
pub(crate) fn on_typed() {
   let Some(shelf) = library::last_shown().filter(|_| overlay::takes_keys()) else {
      return;
   };
   caret::show();
   library::search(&native_input::display_value(FIELD, shelf.typed()));
   worker::redraw(true);
}
