//! The home page, the recent searches, your profile and your friends.

use phencord_common::PhencordConfig;

use super::{
   super::{
      SPEC,
      SpotifyPlayer,
      account::Status,
      friends::tests::{
         anna_plays,
         forget,
      },
      fade,
      language::{
         self,
         Language,
      },
      library::{
         self,
         Filter,
         Found,
         Item,
         Load,
         Page,
         Profile,
         Shelf,
         Side,
         Track,
         home::{
            Home,
            Part,
         },
         place,
      },
      on_key,
      fields,
      overlay,
      parts::{
         Layer,
         Part as Drawn,
      },
      preferences,
      scroll,
      state::Song,
      together,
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
      all,
      click_keys,
      part,
      texts,
   },
};
use crate::plugins::api::{
   NativePlugin as _,
   PluginContext,
   Ui,
   UiAction,
};

pub(super) fn at_home() -> Shelf {
   let songs = |names: &[&str]| names.iter().map(|name| Item::Song(Track::for_tests(name))).collect::<Vec<_>>();
   let many: Vec<_> = (0..12).map(|index| format!("Song {index}")).collect();
   let many: Vec<_> = many.iter().map(String::as_str).collect();
   Shelf {
      opened: None,
      side: None,
      home: Home::for_tests([
         (Part::Tiles, vec![Item::List(list("Party")), Item::List(list("Sleep"))]),
         (Part::Recent, songs(&["Wannsee"])),
         (Part::TopSongs, songs(&many)),
      ]),
      profile: Some(Profile {
         id:      "lukas".to_owned(),
         name:    "Lukas".to_owned(),
         picture: None,
      }),
      ..shelf()
   }
}

fn click(key: u32, arg: u64) {
   let config = PhencordConfig::default();
   SpotifyPlayer.on_ui_action(UiAction::new(key, arg), &PluginContext::new(&SPEC, &config));
}

fn window() -> Ui {
   overlay::window().unwrap()
}

fn has(text: &str) -> bool {
   texts(&window()).contains(&text)
}

#[test]
fn starts_with_the_home_page() {
   let _lock = lock();
   library::show_for_tests(at_home());
   worker::set(None);
   for text in ["Welcome back, Lukas", "Recently played", "Wannsee", "Your top songs this month", "Song 0"] {
      assert!(has(text), "{text} is missing: {:?}", texts(&window()));
   }
   assert!(!has("Song 11"), "only one row of them");
   let row = Part::ALL.iter().position(|part| *part == Part::TopSongs).unwrap();
   click(view::SHOW_ALL, row as u64);
   assert!(has("Song 11") && has("Show less"));

   let played = library::plays_for_tests();
   click(view::OPEN_ITEM, place(row + 1, 3));
   assert_eq!(library::plays_for_tests(), played + 1);
   assert_eq!(library::last_play_for_tests().as_deref(), Some("spotify:track:Song 3"));
   worker::set(Some(playing(Song {
      title: "Song 3".to_owned(),
      link: Some("spotify:track:Song 3".to_owned()),
      ..song()
   })));
   click(view::OPEN_ITEM, place(row + 1, 3));
   assert!(!worker::current().unwrap().song().is_playing, "the same song pauses it");

   click(view::OPEN_ITEM, place(1, 1));
   assert_eq!(library::current().unwrap().opened.unwrap().0.name, "Sleep");
   click(view::HOME, 0);
   assert_eq!(library::current().unwrap().page(), Page::Home);
   worker::set(None);
   library::stop();
}

#[test]
fn a_click_into_the_empty_search_shows_the_last_ones() {
   let _lock = lock();
   library::show_for_tests(Shelf {
      history: vec![Item::List(list("Mix")), Item::Song(Track::for_tests("Wannsee"))],
      ..shelf()
   });
   click(view::FOCUS, 0);
   assert!(has("Recent searches") && has("Mix") && has("Wannsee"));
   assert!(has("Late Train Home"), "the opened playlist is still behind it");
   // The lists behind it don't react to the mouse.
   scroll::on_mouse(scroll::SONGS, [400.0, 400.0], Some([10.0, 10.0]), 0.0);
   assert_eq!(scroll::visible(scroll::SONGS, "a", [50.0].into_iter(), None).unwrap().hovered, None);
   scroll::on_mouse(scroll::RECENT, [400.0, 400.0], Some([10.0, 10.0]), 0.0);
   assert_eq!(scroll::visible(scroll::RECENT, "a", [50.0].into_iter(), None).unwrap().hovered, Some(0));
   scroll::forget();
   click(view::OPEN_ITEM, place(0, 1));
   assert!(!has("Recent searches") && !fields::is_typing(), "it's gone after a song was chosen");
   click(view::FOCUS, 0);
   // That song is the first one now.
   click(view::FORGET, place(0, 1));
   assert!(!has("Mix") && has("Wannsee"));
   click(view::LEAVE_RECENT, 0);
   assert!(!has("Recent searches") && !fields::is_typing());
   click(view::FOCUS, 0);
   click(view::FORGET_ALL, 0);
   assert!(has("Recent searches") && !has("Wannsee"));

   library::show_for_tests(Shelf {
      history: vec![Item::Search("wann".to_owned())],
      ..at_home()
   });
   click(view::FOCUS, 0);
   assert!(has("wann") && has("Recently played on all your devices") && has("Wannsee"));
   click(view::OPEN_ITEM, place(0, 0));
   let shelf = library::current().unwrap();
   assert!(shelf.query == "wann" && shelf.page() == Page::Found && fields::is_typing());
   library::stop();
}

#[test]
fn a_click_into_the_top_row_closes_the_recent_searches() {
   let _lock = lock();
   library::show_for_tests(Shelf {
      history: vec![Item::List(list("Mix"))],
      ..shelf()
   });
   // What a click on an empty place in the window does, next to the lists as well.
   let press = || {
      let window = window();
      let layers = all(&window).into_iter().filter_map(|ui| {
         match part(ui) {
            Some(Drawn::Panel(panel)) if panel.layer == Some(Layer::Window) => Some(panel.press),
            _ => None,
         }
      });
      layers.collect::<Vec<_>>()
   };
   assert_eq!(press(), [None]);
   click(view::FOCUS, 0);
   let leave = UiAction::new(view::LEAVE_RECENT, 0);
   assert_eq!(press(), [Some(leave), None], "not in the recent searches themselves");
   click(view::FOCUS, 0);
   assert!(has("Recent searches"), "the field is no empty place");
   for key in [view::LEAVE_RECENT, view::BACK, view::FORWARD, view::FULL, view::FULL, view::HOME, view::PROFILE] {
      click(view::FOCUS, 0);
      assert!(has("Recent searches") && fields::is_typing());
      click(key, 0);
      assert!(!has("Recent searches") && !fields::is_typing(), "{key}");
   }
   assert_eq!(press(), [None]);
   library::stop();
}

#[test]
fn a_cover_on_the_left_plays_and_pauses() {
   let _lock = lock();
   library::show_for_tests(shelf());
   worker::set(None);
   click(view::PLAY_LIST, 1);
   assert_eq!(library::plays_for_tests(), 1);
   assert_eq!(library::current().unwrap().opened.unwrap().0.name, "Party", "it only plays");
   worker::set(Some(playing(Song {
      context: Some("spotify:playlist:Sleep".to_owned()),
      ..song()
   })));
   click(view::PLAY_LIST, 1);
   assert!(!worker::current().unwrap().song().is_playing);
   click(view::PLAY_LIST, 0);
   assert_eq!(library::plays_for_tests(), 2);
   worker::set(None);
   library::stop();
}

#[test]
fn the_profile_changes_language_and_sound() {
   let _lock = lock();
   library::show_for_tests(Shelf {
      account: Status::SignedIn,
      ..at_home()
   });
   click(view::PROFILE, 0);
   assert!(has("Lukas") && has("Loudness") && has("Exclusive mode"));
   click(view::LOUDNESS, 1);
   click(view::EXCLUSIVE, 1);
   assert!(preferences::current().sound.is_exclusive);
   click(view::LANGUAGE, 2);
   assert!(has("Lautheit") && has("Bibliothek") && has("Playlists"));
   click(view::PROFILE, 0);
   assert!(has("Willkommen zurück, Lukas"));
   click(view::LANGUAGE, 0);
   click(view::EXCLUSIVE, 0);
   language::set(Language::English);
   library::stop();
}

#[test]
fn friends_can_be_heard() {
   let _lock = lock();
   library::show_for_tests(Shelf {
      side: Some(Side::Friends),
      ..shelf()
   });
   worker::set(None);
   forget();
   assert!(has("Friends") && !has("Anna"));
   anna_plays("Wannsee");
   assert!(has("Anna") && has("Wannsee") && has("now"));
   assert!(click_keys(&window()).contains(&view::LISTEN_ALONG));
   click(view::LISTEN_ALONG, 1);
   assert!(has("Listening along with Anna"));
   assert_eq!((library::plays_for_tests(), together::friend()), (1, Some(1)));
   // Somebody who chooses their own music doesn't want that anymore.
   click(view::PLAY_HEARD, 1);
   assert_eq!((library::plays_for_tests(), together::friend()), (2, None));
   forget();
   library::stop();
}

/// Everything that was translated shows up in German, and it still fits.
#[test]
fn nothing_important_stays_english() {
   let _lock = lock();
   language::set(Language::German);
   let empty = Shelf {
      query: "a".to_owned(),
      found: Load::Ready(Found::default()),
      shown: Filter::Playlists,
      lists: Load::Ready(Vec::new()),
      side: Some(Side::Info),
      ..shelf()
   };
   let ui = draw(&empty, &Typing::default(), None);
   language::set(Language::English);
   let texts = texts(&ui);
   for text in ["Bibliothek", "Alles", "Alben", "Keine Playlists", "Nichts gefunden", "Klang und Gerät", "Läuft auf"] {
      assert!(texts.contains(&text), "{text} is missing: {texts:?}");
   }
}

#[test]
fn the_list_of_devices_opens_without_the_big_player() {
   let _lock = lock();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = |key, arg| SpotifyPlayer.on_ui_action(UiAction::new(key, arg), &ctx);
   library::stop();
   fade::start(false);
   fade::finish();
   assert!(!overlay::has_window() && !on_key(0x1B, false, false));
   click(view::DEVICES, 0);
   assert!(overlay::has_window() && !overlay::is_big());
   assert_eq!(texts(&overlay::window().unwrap()), ["Looking for your devices"]);
   // Discord still gets all the other keys.
   assert!(!on_key(0x20, false, false) && on_key(0x1B, false, false));
   assert!(!overlay::has_window());
   click(view::DEVICES, 0);
   click(view::CLOSE_MENU, 0);
   assert!(overlay::window().is_none());
   library::stop();
}
