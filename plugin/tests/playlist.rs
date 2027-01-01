//! Searching, sorting and changing a playlist in the big player.

use phencord_common::PhencordConfig;

use super::{
   super::{
      SPEC,
      SpotifyPlayer,
      dragging,
      keyboard::{
         chosen,
         on_key,
      },
      library::{
         self,
         Load,
         Shelf,
         Tracks,
      },
      fields,
      overlay,
      popup,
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
      shelf,
   },
   lock,
   view::{
      click_keys,
      texts,
   },
};
use crate::plugins::api::{
   NativePlugin as _,
   PluginContext,
   Ui,
   UiAction,
};

fn click(key: u32, arg: u64) {
   let config = PhencordConfig::default();
   SpotifyPlayer.on_ui_action(UiAction::new(key, arg), &PluginContext::new(&SPEC, &config));
}

fn party() -> Shelf {
   let tracks = Tracks::for_tests(&["Rain", "Lights", "Apples"]);
   Shelf {
      opened: Some((list("Party"), Load::Ready(tracks))),
      ..shelf()
   }
   .owned_by_me()
}

fn window() -> Ui {
   overlay::window().unwrap()
}

#[test]
fn sorts_a_playlist_with_two_clicks() {
   let _lock = lock();
   worker::set(None);
   library::show_for_tests(party());
   let songs = || {
      let ui = window();
      let known = ["Rain", "Lights", "Apples"];
      let songs = texts(&ui).into_iter().filter(|text| known.contains(text));
      songs.map(str::to_owned).collect::<Vec<_>>()
   };
   assert_eq!(songs(), ["Rain", "Lights", "Apples"]);
   click(view::SORT, 0);
   assert!(popup::is_open() && texts(&window()).contains(&"Recently added"));
   click(view::SORT_BY, 1);
   assert!(!popup::is_open());
   assert_eq!(songs(), ["Apples", "Lights", "Rain"]);
   // The arrows go through them as they are shown.
   for _ in 0..40 {
      if chosen().is_some_and(|action| action.key == view::PLAY_TRACK) {
         break;
      }
      on_key(0x09, true, false);
   }
   let (apples, lights) = (UiAction::new(view::PLAY_TRACK, 2), UiAction::new(view::PLAY_TRACK, 1));
   on_key(0x26, false, false);
   assert_eq!(chosen(), Some(lights));
   on_key(0x26, false, false);
   assert_eq!(chosen(), Some(apples));
   on_key(0x28, false, false);
   assert_eq!(chosen(), Some(lights));
   overlay::give_up();
   library::stop();
}

#[test]
fn both_text_fields_keep_their_own_text() {
   let _lock = lock();
   worker::set(None);
   library::show_for_tests(party());
   click(view::FILTER, 0);
   assert!(fields::is_typing());
   library::search("li");
   let ui = window();
   assert!(texts(&ui).contains(&"Lights") && !texts(&ui).contains(&"Rain"));
   assert!(texts(&ui).contains(&"Search songs, artists, albums and playlists"));
   assert!(!library::current().unwrap().shows_recent());
   click(view::FOCUS, 0);
   assert!(library::current().unwrap().shows_recent());
   click(view::CLEAR_FILTER, 0);
   assert!(texts(&window()).contains(&"Rain"));
   library::search("nothing at all");
   assert!(texts(&window()).contains(&"Nothing found"));
   overlay::give_up();
   library::stop();
}

#[test]
fn asks_before_it_deletes_a_playlist() {
   let _lock = lock();
   worker::set(None);
   library::show_for_tests(party());
   click(view::LIST_MENU, 0);
   assert!(click_keys(&window()).contains(&view::RENAME));
   click(view::DELETE, 0);
   assert!(texts(&window()).contains(&"Delete \"Party\"?"));
   assert_eq!(library::edits_for_tests(), 0);
   click(view::CANCEL, 0);
   assert!(!popup::is_open());

   // The name of somebody else's playlist stays as it is, it can only be saved.
   let foreign = Shelf {
      me: Some("somebody".to_owned()),
      ..party()
   };
   let keys = click_keys(&draw(&foreign, &Typing::default(), None));
   assert!(keys.contains(&view::LIST_MENU) && !keys.contains(&view::NAME));
   library::show_for_tests(foreign);
   click(view::LIST_MENU, 0);
   let ui = window();
   assert!(!click_keys(&ui).contains(&view::RENAME) && texts(&ui).contains(&"Remove from your library"));
   overlay::give_up();
   library::stop();
}

#[test]
fn the_name_of_a_playlist_turns_into_a_text_field() {
   let _lock = lock();
   worker::set(None);
   library::show_for_tests(party());
   let opened = || library::current().unwrap().opened.unwrap().0.name;
   let is_changing = || fields::is_typing() && fields::is_renaming();
   click(view::LIST_MENU, 0);
   click(view::RENAME, 0);
   assert!(is_changing() && !popup::is_open(), "there is no window for it");
   fields::empty_field();
   assert!(texts(&window()).contains(&"Name of the playlist"));
   library::search("Quiet");
   assert!(on_key(0x0D, false, true) && is_changing(), "Enter is still held");
   assert!(on_key(0x0D, false, false) && !fields::is_typing() && !fields::is_renaming());
   assert_eq!((opened().as_str(), library::edits_for_tests()), ("Quiet", 1));

   // A click on the name does the same, and Escape takes it back.
   click(view::NAME, 0);
   library::search("Loud");
   assert!(on_key(0x1B, false, false) && !fields::is_typing() && overlay::is_big());
   assert_eq!((opened().as_str(), library::edits_for_tests()), ("Quiet", 1));

   // Anything else that is clicked saves it, and so does Tab.
   click(view::NAME, 0);
   library::search("Loud");
   click(view::FOCUS, 0);
   assert!(fields::is_typing() && !fields::is_renaming());
   assert_eq!(library::current().unwrap().typed(), "");
   assert_eq!((opened().as_str(), library::edits_for_tests()), ("Loud", 2));
   click(view::NAME, 0);
   library::search("  ");
   assert!(on_key(0x09, false, false) && !fields::is_renaming());
   assert_eq!((opened().as_str(), library::edits_for_tests()), ("Loud", 2), "it needs a name");

   // The second one on the left is opened for it.
   click(view::LIST_MENU, 2);
   click(view::RENAME, 0);
   assert!(is_changing() && opened() == "Sleep");
   assert_eq!(library::current().unwrap().typed(), "Sleep");
   overlay::give_up();
   library::stop();
}

#[test]
fn a_song_can_be_dragged() {
   let _lock = lock();
   worker::set(None);
   library::show_for_tests(party());
   window();
   let mouse = |y: f32| scroll::on_mouse(scroll::SONGS, [500.0, 400.0], Some([5.0, y]), 0.0);
   // Every row is 54 high.
   mouse(20.0);
   window();
   click(view::GRAB, 0);
   mouse(130.0);
   assert_eq!(dragging::held(), Some((0, Some(2))));
   click(view::DROP, 1);
   assert_eq!((dragging::held(), library::edits_for_tests()), (None, 1));
   let titles: Vec<_> = library::current().unwrap().tracks().iter().map(|track| track.title.clone()).collect();
   assert_eq!(titles, ["Lights", "Rain", "Apples"]);

   // Escape lets it go, and the same if the button went up somewhere else.
   click(view::GRAB, 0);
   on_key(0x1B, false, false);
   click(view::GRAB, 100);
   assert_eq!(dragging::held(), None);
   click(view::DROP, 1);
   click(view::GRAB, 0);
   click(view::DROP, 0);
   assert_eq!(library::edits_for_tests(), 1);
   assert!(overlay::is_big());
   overlay::give_up();
   library::stop();
}
