//! Clicks on the home page, in the recent searches, on your profile and in the
//! list of your friends.

use super::{
   account,
   friends,
   library::{
      self,
      Item,
   },
   fields,
   overlay,
   source::open,
   together,
   view,
   worker,
};
use crate::plugins::api::UiAction;

/// Whether what was clicked is already playing or paused.
fn is_loaded(place: u64) -> bool {
   let shown = library::current().zip(worker::current());
   shown.is_some_and(|(shelf, now)| shelf.item(place).is_some_and(|item| shelf.comes_from(item, now.song())))
}

fn open_item(place: u64) {
   let item = library::current().and_then(|shelf| shelf.item(place).cloned());
   match item {
      Some(Item::Song(_)) => {
         play(place);
         if library::leave_recent() {
            fields::type_or_not(false);
         }
      },
      Some(Item::Search(words)) => fields::search_for(&words),
      Some(Item::List(_)) => {
         fields::type_or_not(false);
         library::open_item(place);
      },
      None => {},
   }
}

/// Returns `false` if the click is for something else.
pub(super) fn on_action(action: UiAction) -> bool {
   let place = action.arg;
   match action.key {
      view::HOME => {
         fields::empty_search(false);
         library::go_home();
      },
      view::PROFILE => {
         fields::empty_search(false);
         library::show_profile();
      },
      view::LEAVE_RECENT => {
         fields::type_or_not(false);
         library::leave_recent();
      },
      view::SHOW_ALL => library::show_all(place),
      // The second click of a double click would pause it again.
      view::OPEN_ITEM | view::PLAY_ITEM if action.clicks > 1 => {},
      view::OPEN_ITEM => open_item(place),
      view::PLAY_ITEM => play(place),
      view::FORGET => library::forget(Some(place)),
      view::FORGET_ALL => library::forget(None),
      view::OPEN_PROFILE => {
         let profile = library::current().and_then(|shelf| shelf.profile);
         open(&profile.map_or_else(|| "spotify:".to_owned(), |profile| profile.link()));
      },
      view::SIGN_OUT => account::sign_out(),
      view::PLAY_HEARD => {
         let song = friends::find(place).and_then(|friend| friend.heard.song.link);
         song.into_iter().for_each(library::play_link);
      },
      view::LISTEN_ALONG => together::toggle(place),
      view::OPEN_SPOTIFY => open("spotify:"),
      _ => return false,
   }
   true
}

fn play(place: u64) {
   together::stop();
   if is_loaded(place) {
      // Same as the button at the bottom, so it also goes on where it was.
      overlay::toggle();
   } else {
      library::play_item(place);
   }
}
