//! Opens and closes the big player and takes the clicks and keys in it.
//! `view::big` is how it looks, `library` is what is in it.

use super::{
   account,
   command_for,
   dragging,
   effects,
   fade,
   fields,
   keyboard,
   library::{
      self,
      Field,
   },
   pages,
   popup,
   preferences,
   resizing::{
      self,
      Edge,
   },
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
   plugins::api::{
      MOD_CTRL,
      MOD_SHIFT,
      Ui,
      UiAction,
   },
   ui_tap::take_pressed,
};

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
   let typing = fields::typing(&shelf);
   let now = worker::current();
   let screen = scroll::window().map(|[width, _]| width);
   let (is_full, widths) = (preferences::current().is_full, preferences::current().widths);
   let scene = view::Scene {
      shelf: &shelf,
      typing: &typing,
      now: now.as_ref(),
      time: now_ms(),
      progress: fade::progress(),
      all_rows,
      screen,
      is_full,
      widths,
      room: view::room_for(&shelf, screen, is_full, widths),
   };
   Some(if is_big_visible() { view::big(&scene) } else { view::popup_alone(&scene) })
}

/// The same as the button for play and pause at the bottom.
pub(super) fn toggle() {
   if let Some(command) = command_for(UiAction::new(view::TOGGLE, 0)) {
      worker::send(command);
   }
}

fn close_big() {
   if is_big() {
      fields::leave_name();
      fields::blur();
      shortcuts::stop_recording();
      library::set_open(false);
      dragging::forget();
      resizing::end();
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
   if dragging::cancel() {
      worker::redraw(true);
   } else if library::forget_name() {
      fields::blur();
      worker::redraw(true);
   } else if popup::is_open() {
      popup::close();
      worker::redraw(true);
   } else if library::leave_recent() || library::unmark() {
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
   // Other covers are on the screen now.
   library::wake_up();
   worker::redraw(true);
   true
}

/// Whether what was clicked is already playing or paused.
fn is_loaded(action: UiAction) -> bool {
   let Some((shelf, now)) = library::current().zip(worker::current()) else {
      return false;
   };
   let (song, index) = (now.song(), action.arg as usize);
   match action.key {
      view::PLAY_TRACK | view::PLAY_SIGN => shelf.position_of(song) == Some(index),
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

/// As large as Discord's window, or the normal size again.
fn toggle_full() {
   preferences::change(|preferences| preferences.is_full = !preferences.is_full);
   // Everything is somewhere else now.
   scroll::forget();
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
   if action.key != view::NAME {
      fields::leave_name();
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
      view::FOCUS | view::FILTER => {
         fields::type_with(action.key);
      },
      view::CLEAR => fields::empty_search(true),
      view::CLEAR_FILTER => {
         library::type_in(Field::Songs);
         fields::empty_field();
         fields::type_in(Field::Songs);
      },
      view::LIBRARY => {
         fields::type_with(action.key);
      },
      view::CLEAR_LIBRARY => {
         library::type_in(Field::Library);
         fields::empty_field();
         fields::type_in(Field::Library);
      },
      view::NEW_LIST => {
         fields::blur();
         library::create_empty();
      },
      view::SORT_COLUMN => library::sort_column(action.arg),
      view::SHOW_SONGS => library::open_songs(),
      view::SHOW_SECTION => library::open_section(action.arg),
      view::FULL => {
         if library::leave_recent() {
            fields::blur();
         }
         toggle_full();
      },
      view::BIG_LYRICS => {
         fields::blur();
         library::show_lyrics();
         follow();
      },
      view::RESIZE_LISTS => resizing::start(Edge::Lists),
      view::RESIZE_SIDE => resizing::start(Edge::Side),
      view::RESIZED => resizing::end(),
      view::GRAB => dragging::start(),
      view::DROP => dragging::end(action.arg == 1),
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
         fields::blur();
         library::open_own(action.arg);
      },
      view::OPEN_FOUND => {
         fields::blur();
         library::open_found(action.arg);
      },
      // The second click of a double click would pause it again.
      view::PLAY_SIGN | view::PLAY_LIST if action.clicks > 1 => {},
      view::PLAY_TRACK if action.clicks > 2 => {},
      // Like in Spotify the first click only marks the song, and the second one plays it.
      view::PLAY_TRACK if action.clicks > 0 => {
         fields::blur();
         if action.clicks == 1 {
            library::mark(action.arg, action.modifiers & MOD_CTRL != 0, action.modifiers & MOD_SHIFT != 0);
         } else {
            library::play(Some(action.arg));
         }
      },
      view::PLAY_LIST | view::PLAY_TRACK | view::PLAY_SIGN | view::PLAY_ALL | view::PLAY_FOUND
         if is_loaded(action) =>
      {
         // It also goes on where it was.
         toggle();
      },
      view::PLAY_TRACK | view::PLAY_SIGN => library::play(Some(action.arg)),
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
