//! The text fields: the search, and the one for a new name. Phencord only has one for us, so
//! `Board::naming` decides which of them it is.

use super::{
   board::{
      Named,
      board,
   },
   changes,
   files,
   redraw,
};
use crate::{
   native_input::{
      self,
      InputField,
   },
   plugins::spotify_player::{
      caret,
      kit::Typing,
   },
};

const FIELD: InputField = InputField::SpotifySearch;

pub(super) fn is_typing() -> bool {
   native_input::is_focused(FIELD)
}

/// What the field looks like, `text` is what is in it. Only one of them can have the keys.
pub(super) fn state(text: &str, is_name: bool) -> Typing {
   let has_focus = is_typing() && board().naming.is_some() == is_name;
   Typing {
      text: text.to_owned(),
      has_focus,
      all_selected: has_focus && native_input::is_select_all(FIELD),
   }
}

fn focus(text: &str) {
   blur();
   native_input::focus(FIELD, text);
   caret::show();
}

pub(super) fn blur() {
   if is_typing() {
      native_input::blur();
   }
}

/// Somebody clicked into the search field.
pub(super) fn search() {
   leave_name();
   let query = board().query.clone();
   if !is_typing() {
      focus(&query);
   }
}

pub(super) fn clear() {
   board().query.clear();
   native_input::clear_field_if_focused(FIELD, "");
}

/// Turns the name into a text field.
pub(super) fn name(named: Named) {
   let text = match &named {
      Named::Sound(id) => files::name_of(id).to_owned(),
      Named::Folder(folder) => folder.clone(),
   };
   board().naming = Some((named, text.clone()));
   focus(&text);
}

/// The new name is saved as soon as somebody does something else.
pub(crate) fn leave_name() {
   let naming = board().naming.take();
   if let Some((named, text)) = naming {
      blur();
      changes::set_name(named, &text);
      redraw();
   }
}

pub(super) fn cancel_name() {
   board().naming = None;
   blur();
}

/// Something was typed.
pub(crate) fn on_typed() {
   caret::show();
   let mut board = board();
   let board = &mut *board;
   let text = board.naming.as_mut().map_or(&mut board.query, |(_, text)| text);
   *text = native_input::display_value(FIELD, text);
   redraw();
}
