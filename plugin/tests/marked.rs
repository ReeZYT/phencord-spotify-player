//! Clicks on songs, on the names in them and on the arrows at the top.

use super::{
   super::{
      fields,
      library::{
         self,
         Kind,
         Load,
         Shelf,
         Tracks,
      },
      overlay,
      preferences,
      scroll,
      view::{
         self,
         Typing,
      },
      worker,
   },
   big::{
      draw,
      list,
   },
   lock,
   view::{
      click_keys,
      texts,
   },
};
use crate::plugins::api::{
   MOD_CTRL,
   NativePlugin as _,
   PluginContext,
   UiAction,
};

fn click(key: u32, arg: u64, clicks: u8, modifiers: u8) {
   let config = phencord_common::PhencordConfig::default();
   let ctx = PluginContext::new(&super::super::SPEC, &config);
   let action = UiAction {
      clicks,
      modifiers,
      trusted_pointer: true,
      ..UiAction::new(key, arg)
   };
   super::super::SpotifyPlayer.on_ui_action(action, &ctx);
}

fn party() -> Shelf {
   let tracks = Tracks::for_tests(&["Rain", "Lights", "Apples"]);
   let mut shelf = Shelf::empty();
   shelf.lists = Load::Ready(vec![list("Party"), list("Sleep")]);
   shelf.opened = Some((list("Party"), Load::Ready(tracks)));
   shelf.owned_by_me()
}

fn marked() -> usize {
   library::current().unwrap().marked.count()
}

#[test]
fn one_click_marks_and_two_play() {
   let _lock = lock();
   worker::set(None);
   library::show_for_tests(party());
   click(view::PLAY_TRACK, 0, 1, 0);
   click(view::PLAY_TRACK, 2, 1, MOD_CTRL);
   assert_eq!((marked(), library::plays_for_tests()), (2, 0));
   assert!(texts(&overlay::window().unwrap()).contains(&"2 songs marked"));
   click(view::PLAY_TRACK, 1, 1, 0);
   click(view::PLAY_TRACK, 1, 2, 0);
   assert_eq!((marked(), library::plays_for_tests()), (1, 1));
   // The sign in front of it only needs one.
   click(view::PLAY_SIGN, 2, 1, 0);
   assert_eq!(library::plays_for_tests(), 2);
   // Escape first takes back what is marked.
   click(view::PLAY_TRACK, 0, 1, 0);
   click(view::PLAY_TRACK, 2, 1, MOD_CTRL);
   assert!(super::super::on_key(0x1B, false, false) && marked() == 0 && overlay::is_big());
   overlay::give_up();
   library::stop();
}

#[test]
fn the_arrows_lead_back_and_forward() {
   let _lock = lock();
   worker::set(None);
   library::show_for_tests(party());
   let opened = || library::current().unwrap().opened.map(|(list, _)| list.name);
   click(view::OPEN_LIST, 1, 1, 0);
   assert_eq!(opened().as_deref(), Some("Sleep"));
   click(view::BACK, 0, 1, 0);
   assert_eq!(opened().as_deref(), Some("Party"));
   click(view::FORWARD, 0, 1, 0);
   assert_eq!(opened().as_deref(), Some("Sleep"));
   overlay::give_up();
   library::stop();
}

#[test]
fn every_list_has_a_menu() {
   let _lock = lock();
   worker::set(None);
   let mut shelf = party();
   let mut album = list("Maps");
   album.kind = Kind::Album;
   shelf.opened = Some((album, Load::Ready(Tracks::for_tests(&["Rain"]))));
   assert!(click_keys(&draw(&shelf, &Typing::default(), None)).contains(&view::LIST_MENU));
   library::show_for_tests(shelf);
   click(view::LIST_MENU, 0, 1, 0);
   let ui = overlay::window().unwrap();
   let texts = texts(&ui);
   assert!(texts.contains(&"Add to queue") && texts.contains(&"Copy link") && !texts.contains(&"Rename"));
   overlay::give_up();
   library::stop();
}

#[test]
fn fills_the_window_and_remembers_that() {
   let _lock = lock();
   worker::set(None);
   let before = preferences::current();
   library::show_for_tests(party());
   scroll::on_window([1600.0, 900.0]);
   assert!(!click_keys(&overlay::window().unwrap()).contains(&view::ALBUM_OF));
   click(view::FULL, 0, 1, 0);
   assert!(preferences::current().is_full);
   click(view::FULL, 0, 1, 0);
   assert!(!preferences::current().is_full && !fields::is_typing());
   preferences::change(|preferences| *preferences = before);
   overlay::give_up();
   library::stop();
}
