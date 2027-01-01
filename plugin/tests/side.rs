//! The right side of the big player, the menu of a song and the filters.

use std::sync::Arc;

use phencord_common::PhencordConfig;

use super::{
   super::{
      SPEC,
      SpotifyPlayer,
      library::{
         self,
         Filter,
         Found,
         Kind,
         List,
         Load,
         Shelf,
         Side,
      },
      lyrics::tests::from_lrc,
      on_key,
      fields,
      overlay,
      source::now_ms,
      state::{
         Position,
         Song,
      },
      view::{
         self,
         Typing,
      },
      worker,
   },
   big::{
      draw,
      list,
      shelf,
   },
   lock,
   playing,
   song,
   view::{
      click_keys,
      discords_buttons,
      texts,
   },
};
use crate::plugins::api::{
   NativePlugin as _,
   PluginContext,
   UiAction,
};

#[test]
fn a_song_has_a_menu() {
   let _lock = lock();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = |key, arg| SpotifyPlayer.on_ui_action(UiAction::new(key, arg), &ctx);
   let ui = || overlay::window().unwrap();
   worker::set(None);
   library::show_for_tests(shelf());
   click(view::MENU, 0);
   let before = ui();
   let texts_before = texts(&before);
   assert!(texts_before.contains(&"Copy song link") && !texts_before.contains(&"Remove from this playlist"));
   assert!(texts_before.contains(&"Needs a client ID, see README"), "{texts_before:?}");
   on_key(0x1B, false, false);
   assert!(overlay::is_big() && !click_keys(&ui()).contains(&view::CHOOSE));

   library::show_for_tests(shelf().owned_by_me());
   click(view::MENU, 0);
   assert!(texts(&ui()).contains(&"Remove from this playlist"));
   // The first one opens the picker.
   click(view::CHOOSE, 0);
   let keys = click_keys(&ui());
   assert!(keys.contains(&view::CREATE) && !keys.contains(&view::CHOOSE));
   click(view::CANCEL, 0);
   click(view::MENU, 0);
   click(view::CHOOSE, 2);
   assert_eq!(library::edits_for_tests(), 1);
   library::stop();
}

#[test]
fn the_right_side_shows_lyrics_queue_and_info() {
   let _lock = lock();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = |key, arg| SpotifyPlayer.on_ui_action(UiAction::new(key, arg), &ctx);
   let has = |text: &str| texts(&overlay::window().unwrap()).contains(&text);
   library::show_for_tests(shelf());
   worker::set(Some(playing(Song {
      lyrics: Some(Arc::new(from_lrc("[00:10.00]First line\n[01:20.00]Second line"))),
      device: Some("iPhone".to_owned()),
      ..song()
   })));
   assert!(has("Now playing"));
   click(view::SIDE + 1, 0);
   assert!(has("First line") && has("Second line"));
   click(view::LINE, 10_000);
   let position = worker::current().unwrap().position(now_ms());
   assert!((10_000..11_000).contains(&position), "{position}");
   click(view::SIDE + 4, 0);
   assert!(has("iPhone") && has("Crossfade and Automix"));
   click(view::SIDE + 4, 0);
   assert!(!has("Crossfade and Automix"));
   worker::set(None);
   library::stop();
}

#[test]
fn every_button_on_the_right_works() {
   let _lock = lock();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   library::show_for_tests(shelf());
   worker::set(Some(playing(song())));
   let click = |key| {
      SpotifyPlayer.on_ui_action(UiAction::new(key, 0), &ctx);
      let ui = overlay::window().unwrap();
      let mut keys = discords_buttons(&ui);
      let count = keys.len();
      keys.sort_unstable();
      keys.dedup();
      assert_eq!(keys.len(), count, "two buttons have the same key");
      assert!((0..5).all(|index| keys.contains(&(view::SIDE + index))));
      let is_open = keys.contains(&view::CLOSE_SIDE);
      assert_eq!(is_open, library::current().unwrap().side.is_some());
      library::current().unwrap().side
   };
   assert_eq!(click(view::CLOSE_SIDE), None);
   // Each one opens its side from any other one, and closes it again.
   for (key, side) in (view::SIDE..).zip(Side::ALL) {
      for before in view::SIDE..view::CLOSE_SIDE {
         click(view::CLOSE_SIDE);
         click(before);
         let expected = (before != key).then_some(side);
         assert_eq!(click(key), expected, "{side:?} after {before}");
      }
      click(view::CLOSE_SIDE);
      assert_eq!(click(key), Some(side));
      assert_eq!(click(view::CLOSE_SIDE), None);
   }
   worker::set(None);
   library::stop();
}

#[test]
fn space_and_m_work_without_choosing_anything() {
   const SPACE: usize = 0x20;
   const RIGHT: usize = 0x27;
   const M: usize = 0x4D;
   let _lock = lock();
   library::show_for_tests(shelf());
   worker::set(Some(playing(Song {
      volume: Some(50),
      position: Some(Position { ms: 1_000, at: now_ms() }),
      ..song()
   })));
   fields::type_or_not(false);
   let now = || worker::current().unwrap();
   assert!(on_key(SPACE, false, false) && !now().song().is_playing);
   assert!(on_key(RIGHT, false, false) && now().position(now_ms()) >= 6_000);
   assert!(on_key(M, false, false) && now().song().volume == Some(0));
   assert!(on_key(M, false, true) && now().song().volume == Some(0), "only once while it's held");
   fields::type_or_not(true);
   assert!(!on_key(M, false, false), "it's typed into the field");
   fields::type_or_not(false);
   worker::set(None);
   library::stop();
}

#[test]
fn filters_the_search_results() {
   let found = Found {
      tracks: vec![library::Track::for_tests("Wannsee")],
      lists:  vec![list("Mix"), List::new(Kind::Artist, "1", "Somebody")],
      ..Found::default()
   };
   let shelf = |found_shown| {
      Shelf {
         query: "a".to_owned(),
         found: Load::Ready(found.clone()),
         found_shown,
         ..shelf()
      }
   };
   let shown = |filter| {
      let ui = draw(&shelf(filter), &Typing::default(), None);
      ["Wannsee", "Mix", "Somebody"].map(|text| texts(&ui).contains(&text))
   };
   assert_eq!(shown(Filter::All), [true, true, true]);
   assert_eq!(shown(Filter::Songs), [true, false, false]);
   assert_eq!(shown(Filter::Artists), [false, false, true]);
   assert_eq!(shown(Filter::Albums), [false, false, false]);
}
