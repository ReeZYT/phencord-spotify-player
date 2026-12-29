//! Opens and closes the big player and takes the clicks and keys in it.
//! `view::big` is how it looks, `library` is what is in it.

use super::{
   account,
   command_for,
   fade,
   keyboard,
   library,
   popup,
   scroll,
   source::now_ms,
   state::NowPlaying,
   ticker,
   view,
   worker::{
      self,
      Command,
   },
};
use crate::{
   native_input::{
      self,
      InputField,
   },
   plugins::api::{
      Ui,
      UiAction,
   },
   ui_tap::take_pressed,
};

const SEARCH: InputField = InputField::SpotifySearch;

pub(crate) fn is_big() -> bool {
   library::is_open()
}

/// Also while it fades out.
pub(crate) fn is_big_visible() -> bool {
   is_big() || fade::progress() > 0.0
}

/// The big player, `None` while it can't be seen.
pub(crate) fn window() -> Option<Ui> {
   if library::shows_lyrics() {
      ticker::was_drawn();
   }
   content(false).map(keyboard::mark)
}

/// Without what the keyboard has chosen. For `all_rows` see [`view::Scene`].
pub(super) fn content(all_rows: bool) -> Option<Ui> {
   let shelf = library::last_shown().filter(|_| is_big_visible())?;
   let has_focus = is_typing();
   let typing = view::Typing {
      text: native_input::display_value(SEARCH, typed_text(&shelf)),
      has_focus,
      all_selected: has_focus && native_input::is_select_all(SEARCH),
   };
   let screen = scroll::window().map(|[width, _]| width);
   Some(view::big(&view::Scene {
      shelf: &shelf,
      typing: &typing,
      now: worker::current().as_ref(),
      time: now_ms(),
      progress: fade::progress(),
      all_rows,
      screen,
      room: view::room_for(&shelf, screen),
   }))
}

/// What is in the text field. The picker has its own one, but there is never more
/// than one that can be used.
fn typed_text(shelf: &library::Shelf) -> &str {
   shelf.picker.as_ref().map_or(&shelf.query, |picker| &picker.query)
}

pub(super) fn is_typing() -> bool {
   native_input::is_focused(SEARCH)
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
   if let Some(shelf) = library::current() {
      native_input::focus(SEARCH, typed_text(&shelf));
   }
}

fn blur() {
   if is_typing() {
      native_input::blur();
   }
}

fn close_big() {
   if is_big() {
      blur();
      library::set_open(false);
      scroll::forget();
      fade::start(false);
      worker::redraw(true);
   }
}

/// For when it can't be drawn. It would keep taking the keyboard otherwise.
pub(crate) fn give_up() {
   close_big();
   fade::finish();
}

/// Closes the menu or the picker, or the whole window without one.
pub(super) fn on_escape() {
   if popup::is_open() {
      popup::close();
      worker::redraw(true);
   } else {
      close_big();
   }
}

/// The mouse wheel was turned. Returns whether nobody else should get it.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn on_wheel(steps: f32) -> bool {
   if !is_big() || !scroll::is_ready() {
      return false;
   }
   scroll::on_wheel(steps, popup::is_open());
   library::load_more_at_end();
   worker::redraw(true);
   true
}

/// A key was pressed in one of Phencord's text fields.
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))]
pub(crate) fn on_typed() {
   let Some(shelf) = library::current() else {
      return;
   };
   library::search(&native_input::display_value(SEARCH, typed_text(&shelf)));
   worker::redraw(true);
}

/// Whether what was clicked is already playing or paused.
fn is_loaded(action: UiAction) -> bool {
   let Some((shelf, now)) = library::current().zip(worker::current()) else {
      return false;
   };
   let (song, index) = (now.song(), action.arg as usize);
   match action.key {
      view::PLAY_TRACK => shelf.position_of(song) == Some(index),
      view::PLAY_ALL => shelf.opened.is_some_and(|(list, _)| list.is_source_of(song)),
      view::PLAY_FOUND => {
         shelf.results().get(index).is_some_and(|list| list.is_source_of(song))
      },
      _ => false,
   }
}

/// Jumps to this position in the song.
fn seek(ms: u64) {
   let command = worker::change(|now| {
      now.seek(ms, now_ms());
      Some(Command::Seek(ms))
   });
   if let Some(command) = command {
      worker::send(command);
   }
}

/// Loads the queue if somebody can see it.
fn follow() {
   library::follow(worker::current().as_ref().map(NowPlaying::song));
}

/// Returns `false` if the click is not for the big player.
pub(super) fn on_action(action: UiAction) -> bool {
   keyboard::choose(None);
   let place = take_pressed();
   if popup::on_action(action, place) {
      worker::redraw(true);
      return true;
   }
   match action.key {
      view::EXPAND => {
         library::set_open(true);
         fade::start(true);
         // So you can start typing right away.
         focus();
      },
      view::CLOSE => close_big(),
      view::FOCUS => focus(),
      view::CLEAR => {
         library::search("");
         native_input::clear_field_if_focused(SEARCH, "");
         focus();
      },
      view::SIGN_IN => account::start_sign_in(),
      view::LIKE => {
         if let Some(now) = worker::current() {
            library::like_playing(now.song());
         }
      },
      key if (view::SIDE..=view::CLOSE_SIDE).contains(&key) => {
         library::show_side((key - view::SIDE) as usize);
         scroll::leave();
         follow();
      },
      view::OWN_FILTER => library::filter_own(action.arg),
      view::FOUND_FILTER => library::filter_found(action.arg),
      view::PLAY_QUEUED => {
         let context = worker::current().and_then(|now| now.song().context.clone());
         library::play_queued(action.arg, context);
      },
      view::RETRY => {
         library::retry();
         follow();
      },
      view::LINE => seek(action.arg),
      // We know exactly where the mouse is on the bar of the big player.
      view::SEEK => {
         let Some((now, part)) = worker::current().zip(scroll::pointer().filter(|_| is_big())) else {
            return false;
         };
         seek((f64::from(part) * now.song().duration_ms as f64) as u64);
      },
      key if (view::SCROLL..view::SCROLL + 4).contains(&key) => {
         scroll::on_bar((key - view::SCROLL) as usize, action.arg);
         library::load_more_at_end();
      },
      // The first click of a double click has already opened it.
      view::OPEN_LIST if action.clicks == 2 => library::play_own(action.arg),
      view::OPEN_LIST => {
         blur();
         library::open_own(action.arg);
      },
      view::OPEN_FOUND => {
         blur();
         library::open_found(action.arg);
      },
      // The second click of a double click would pause it again.
      view::PLAY_TRACK if action.clicks > 1 => {},
      view::PLAY_TRACK | view::PLAY_ALL | view::PLAY_FOUND if is_loaded(action) => {
         // Same as the button at the bottom, so it also goes on where it was.
         if let Some(command) = command_for(UiAction::new(view::TOGGLE, 0)) {
            worker::send(command);
         }
      },
      view::PLAY_TRACK => library::play(Some(action.arg)),
      view::PLAY_ALL => library::play(None),
      view::PLAY_FOUND => library::play_found(action.arg),
      view::MORE => library::load_more(),
      _ => return false,
   }
   worker::redraw(true);
   true
}
