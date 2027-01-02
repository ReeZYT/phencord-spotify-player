//! The text fields. Phencord only has one for us, so `Desk::typing` says which of them it
//! is right now.

use std::time::Instant;

use super::{
   activity::Input,
   desk::{
      Desk,
      desk,
   },
   redraw,
   settings,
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

fn is_typing() -> bool {
   native_input::is_focused(FIELD)
}

fn text_of(desk: &mut Desk, input: Input) -> &mut String {
   match input {
      Input::AppId => &mut desk.typed_id,
      _ => desk.draft.text_mut(input).unwrap_or(&mut desk.query),
   }
}

/// What the field looks like.
pub(super) fn state(desk: &Desk, input: Input) -> Typing {
   let has_focus = desk.typing == Some(input) && is_typing();
   let text = match input {
      Input::AppId => &desk.typed_id,
      Input::Search => &desk.query,
      _ => desk.draft.text(input),
   };
   Typing {
      text: text.to_owned(),
      has_focus,
      all_selected: has_focus && native_input::is_select_all(FIELD),
   }
}

pub(super) fn focus(input: Option<Input>) {
   let Some(input) = input.filter(|input| !desk().is_locked(*input)) else {
      leave();
      return;
   };
   let mut desk = desk();
   let is_same = desk.typing == Some(input);
   let has_left_id = desk.typing == Some(Input::AppId) && !is_same;
   desk.typing = Some(input);
   let text = text_of(&mut desk, input).clone();
   drop(desk);
   if has_left_id {
      settings::use_typed_id();
   }
   if !is_same {
      // Without letting it go, or it would look like somebody has stopped typing.
      native_input::clear_field_if_focused(FIELD, &text);
   }
   // Always, because Phencord takes the keys away after a click that doesn't ask for them.
   native_input::focus(FIELD, &text);
   // In case `stopped_typing` was faster.
   self::desk().typing = Some(input);
   caret::show();
}

/// Empties the field, somebody can go on typing there.
pub(super) fn clear(input: Option<Input>) {
   if let Some(input) = input {
      let mut desk = desk();
      if desk.is_locked(input) {
         return;
      }
      text_of(&mut desk, input).clear();
      drop(desk);
      focus(Some(input));
      native_input::clear_field_if_focused(FIELD, "");
   }
}

pub(super) fn leave() {
   stop();
   if is_typing() {
      native_input::blur();
   }
}

/// Tab goes to the next field. Returns whether somebody types at all.
pub(super) fn go_on(is_back: bool) -> bool {
   let last = desk().typing;
   let mut next = last.map_or(Input::Title, |input| input.next(is_back));
   while desk().is_locked(next) {
      next = next.next(is_back);
   }
   focus(Some(next));
   last.is_some()
}

/// Something was typed.
pub(crate) fn on_typed() {
   caret::show();
   let mut desk = desk();
   if let Some(input) = desk.typing {
      let text = text_of(&mut desk, input);
      // Something that was copied can have more than one line.
      *text = native_input::display_value(FIELD, text).replace(['\r', '\n'], " ");
      desk.typed_at = Some(Instant::now());
   }
   drop(desk);
   redraw();
}

/// Somebody clicked next to the field.
pub(crate) fn stopped_typing() {
   if !is_typing() {
      stop();
   }
}

fn stop() {
   let last = desk().typing.take();
   if last == Some(Input::AppId) {
      settings::use_typed_id();
   }
}
