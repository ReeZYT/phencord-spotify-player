//! Opens and closes the big player and takes the clicks and keys in it.
//! `view::big` is how it looks, `library` is what is in it.

use super::{
   account,
   caret,
   command_for,
   effects,
   fade,
   keyboard,
   library,
   pages,
   popup,
   scroll,
   shortcuts,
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

/// Whether the keys and the mouse wheel are for us. The window that asks for
/// playlists also exists without the big player.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn takes_keys() -> bool {
   is_big() || popup::is_open()
}

/// Also while it fades out.
fn is_big_visible() -> bool {
   is_big() || fade::progress() > 0.0
}

/// Whether there is anything over the rest of Discord.
pub(crate) fn has_window() -> bool {
   is_big_visible() || popup::is_open()
}

/// The big player, or only a window that the small one has opened. `None` while
/// there's nothing.
pub(crate) fn window() -> Option<Ui> {
   if is_big_visible() {
      effects::was_drawn();
      if library::shows_lyrics() {
         ticker::was_drawn();
      }
   }
   content(false).map(keyboard::mark)
}

/// Without what the keyboard has chosen. For `all_rows` see [`view::Scene`].
pub(super) fn content(all_rows: bool) -> Option<Ui> {
   let shelf = library::last_shown().filter(|_| has_window())?;
   let has_focus = is_typing();
   let typing = view::Typing {
      text: native_input::display_value(SEARCH, typed_text(&shelf)),
      has_focus,
      all_selected: has_focus && native_input::is_select_all(SEARCH),
   };
   let now = worker::current();
   let screen = scroll::window().map(|[width, _]| width);
   let scene = view::Scene {
      shelf: &shelf,
      typing: &typing,
      now: now.as_ref(),
      time: now_ms(),
      progress: fade::progress(),
      all_rows,
      screen,
      room: view::room_for(&shelf, screen),
   };
   Some(if is_big_visible() { view::big(&scene) } else { view::popup_alone(&scene) })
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
   if let Some(shelf) = library::last_shown().filter(|_| takes_keys()) {
      native_input::focus(SEARCH, typed_text(&shelf));
      library::show_recent();
      caret::show();
   }
}

/// As if somebody had typed this.
pub(super) fn search_for(words: &str) {
   library::search(words);
   native_input::clear_field_if_focused(SEARCH, words);
   native_input::focus(SEARCH, words);
   caret::show();
}

/// `is_typing` says whether somebody wants to type something else then.
pub(super) fn empty_search(is_typing: bool) {
   library::search("");
   native_input::clear_field_if_focused(SEARCH, "");
   type_or_not(is_typing);
}

/// The same as the button for play and pause at the bottom.
pub(super) fn toggle() {
   if let Some(command) = command_for(UiAction::new(view::TOGGLE, 0)) {
      worker::send(command);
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
      shortcuts::stop_recording();
      library::set_open(false);
      scroll::forget();
      fade::start(false);
      worker::redraw(true);
   }
}

/// For when it can't be drawn. It would keep taking the keyboard otherwise.
pub(crate) fn give_up() {
   popup::close();
   close_big();
   fade::finish();
}

/// Closes what is on top of everything else, or the whole window.
pub(super) fn on_escape() {
   if popup::is_open() {
      popup::close();
      worker::redraw(true);
   } else if library::leave_recent() {
      worker::redraw(true);
   } else {
      close_big();
   }
}

/// The mouse wheel was turned. Returns whether nobody else should get it.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn on_wheel(steps: f32) -> bool {
   if !takes_keys() || !scroll::is_ready() {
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
   let Some(shelf) = library::last_shown().filter(|_| takes_keys()) else {
      return;
   };
   caret::show();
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
      view::PLAY_ALL => shelf.opened.as_ref().is_some_and(|(list, _)| shelf.is_source(list, song)),
      view::PLAY_LIST => {
         let list = shelf.own().ready().and_then(|lists| lists.get(index));
         list.is_some_and(|list| shelf.is_source(list, song))
      },
      view::PLAY_FOUND => {
         shelf.results().get(index).is_some_and(|list| shelf.is_source(list, song))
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
   if action.key != view::SHORTCUT {
      shortcuts::stop_recording();
   }
   let place = take_pressed();
   if popup::on_action(action, place) {
      worker::redraw(true);
      return true;
   }
   match action.key {
      view::EXPAND => {
         library::set_open(true);
         fade::start(true);
      },
      view::CLOSE => close_big(),
      view::SHORTCUT => shortcuts::record(action.arg as usize),
      view::KEEP => library::toggle_kept(),
      view::FOCUS => focus(),
      view::CLEAR => empty_search(true),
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
      key if (view::SCROLL..=view::SCROLL + scroll::RECENT as u32).contains(&key) => {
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
      view::PLAY_TRACK | view::PLAY_LIST if action.clicks > 1 => {},
      view::PLAY_LIST | view::PLAY_TRACK | view::PLAY_ALL | view::PLAY_FOUND if is_loaded(action) => {
         // It also goes on where it was.
         toggle();
      },
      view::PLAY_TRACK => library::play(Some(action.arg)),
      view::PLAY_ALL => library::play(None),
      view::PLAY_LIST => library::play_own(action.arg),
      view::PLAY_FOUND => library::play_found(action.arg),
      view::MORE => library::load_more(),
      _ if pages::on_action(action) => {},
      _ => return false,
   }
   worker::redraw(true);
   true
}
