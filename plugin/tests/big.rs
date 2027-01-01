//! The big player: what it shows and which clicks it takes.

use phencord_common::PhencordConfig;

use super::{
   super::{
      SPEC,
      SpotifyPlayer,
      account::Status,
      fade,
      library::{
         self,
         Found,
         Kind,
         List,
         Load,
         Shelf,
         Tracks,
      },
      on_key,
      fields,
      overlay,
      parts::Glyph,
      preferences::Widths,
      state::{
         NowPlaying,
         Song,
      },
      view::{
         self,
         Scene,
         Typing,
      },
      worker,
   },
   T,
   lock,
   playing,
   song,
   view::{
      click_keys,
      texts,
      glyph_of,
   },
};
use crate::plugins::api::{
   Ui,
   NativePlugin as _,
   PluginContext,
   UiAction,
};

pub(super) fn list(name: &str) -> List {
   List {
      kind:      Kind::Playlist,
      id:        name.to_owned(),
      name:      name.to_owned(),
      by:        "Lukas".to_owned(),
      owner:     String::new(),
      cover_url: None,
      count:     Some(1),
      version:   String::new(),
      about:     String::new(),
      is_public: None,
   }
}

/// One opened playlist with one song.
pub(super) fn shelf() -> Shelf {
   let track = library::Track::for_tests("Late Train Home");
   let tracks = Tracks {
      items: vec![track],
      next:  Some(50),
      ..Tracks::default()
   };
   Shelf {
      lists: Load::Ready(vec![list("Party"), list("Sleep")]),
      opened: Some((list("Party"), Load::Ready(tracks))),
      ..Shelf::empty()
   }
}

pub(super) fn draw(shelf: &Shelf, typing: &Typing, now: Option<&NowPlaying>) -> Ui {
   view::big(&Scene {
      shelf,
      typing,
      now,
      time: T,
      progress: 1.0,
      all_rows: false,
      screen: None,
      is_full: false,
      widths: Widths::NORMAL,
      room: view::room_for(shelf, None, false, Widths::NORMAL),
   })
}

#[test]
fn shows_playlists_and_songs() {
   let ui = draw(&shelf(), &Typing::default(), Some(&playing(song())));
   let texts = texts(&ui);
   for text in ["Party", "Sleep", "Late Train Home", "Show more", "1:26"] {
      assert!(texts.contains(&text), "{text} is missing: {texts:?}");
   }
   let keys = click_keys(&ui);
   for key in [
      view::CLOSE,
      view::FOCUS,
      view::OPEN_LIST,
      view::PLAY_ALL,
      view::PLAY_TRACK,
      view::MORE,
      view::TOGGLE,
      view::SEEK,
      view::VOLUME,
   ] {
      assert!(keys.contains(&key), "{key} is missing: {keys:?}");
   }
   assert!(!keys.contains(&view::OPEN_FOUND));
}

#[test]
fn shows_search_results_instead_while_there_is_text() {
   let found = Found {
      tracks: Vec::new(),
      lists:  vec![list("Mix")],
      ..Found::default()
   };
   let shelf = Shelf {
      query: "mix".to_owned(),
      found: Load::Ready(found),
      ..shelf()
   };
   let typing = Typing {
      text:         "mix".to_owned(),
      has_focus:    true,
      all_selected: false,
   };
   assert!(!click_keys(&draw(&shelf, &Typing::default(), None)).contains(&view::CLEAR));
   let ui = draw(&shelf, &typing, None);
   assert!(texts(&ui).contains(&"mix") && texts(&ui).contains(&"Mix"));
   let keys = click_keys(&ui);
   assert!(keys.contains(&view::CLEAR) && keys.contains(&view::PLAY_FOUND));
   assert!(keys.contains(&view::OPEN_FOUND) && !keys.contains(&view::PLAY_ALL));
   assert!(!keys.contains(&view::TOGGLE), "nothing is playing");
}

#[test]
fn a_playing_playlist_can_be_paused() {
   let _lock = lock();
   let from = |id: &str, is_playing| {
      playing(Song {
         context: Some(format!("spotify:playlist:{id}")),
         is_playing,
         ..song()
      })
   };
   let glyph = |now: &NowPlaying| {
      let ui = draw(&shelf(), &Typing::default(), Some(now));
      glyph_of(&ui, view::PLAY_ALL)
   };
   assert_eq!(glyph(&from("Party", true)), Some(Glyph::Pause));
   assert_eq!(glyph(&from("Party", false)), Some(Glyph::Play));
   assert_eq!(glyph(&from("Sleep", true)), Some(Glyph::Play));

   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = || SpotifyPlayer.on_ui_action(UiAction::new(view::PLAY_ALL, 0), &ctx);
   library::show_for_tests(shelf());
   worker::set(Some(from("Party", true)));
   click();
   assert!(!worker::current().unwrap().song().is_playing);
   // It goes on where it was instead of starting over.
   click();
   assert!(worker::current().unwrap().song().is_playing);
   assert_eq!(library::plays_for_tests(), 0);
   worker::set(Some(from("Sleep", true)));
   click();
   assert_eq!(library::plays_for_tests(), 1);
   worker::set(None);
   library::stop();
}

#[test]
fn opens_and_closes() {
   let _lock = lock();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = |key| SpotifyPlayer.on_ui_action(UiAction::new(key, 0), &ctx);
   worker::set(None);
   assert!(!overlay::is_big());

   click(view::EXPAND);
   assert!(overlay::is_big());
   let ui = overlay::window().expect("it's open");
   assert!(!fields::is_typing(), "the search waits for a click, so Space and M work right away");
   assert!(texts(&ui).iter().any(|text| text.starts_with("Search")));
   click(view::FOCUS);
   assert!(fields::is_typing());

   click(view::CLOSE);
   assert!(!overlay::is_big());
   // It fades out first, but not if the animations are turned off in Windows.
   fade::finish();
   assert!(!overlay::has_window() && overlay::window().is_none());
   click(view::EXPAND);
   assert!(!fields::is_typing(), "also when it was open before");
   click(view::FOCUS);
   const TAB: usize = 0x09;
   const ESCAPE: usize = 0x1B;
   assert!(!on_key(ESCAPE, false, false), "the text field takes it first");
   assert!(on_key(TAB, false, false) && !fields::is_typing());
   assert!(on_key(ESCAPE, false, false) && overlay::is_big(), "first the recent searches");
   assert!(on_key(ESCAPE, false, false) && !overlay::is_big());
   assert!(!on_key(TAB, false, false), "it's closed");
   library::stop();
}

#[test]
fn a_double_click_plays_a_playlist_once() {
   let _lock = lock();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = |key, clicks| {
      let action = UiAction {
         clicks,
         ..UiAction::new(key, 0)
      };
      SpotifyPlayer.on_ui_action(action, &ctx);
   };
   library::show_for_tests(shelf());
   click(view::OPEN_LIST, 1);
   assert_eq!(library::plays_for_tests(), 0);
   click(view::OPEN_LIST, 2);
   click(view::OPEN_LIST, 3);
   assert_eq!(library::plays_for_tests(), 1);

   library::show_for_tests(shelf());
   click(view::PLAY_TRACK, 1);
   click(view::PLAY_TRACK, 2);
   assert_eq!(library::plays_for_tests(), 1);
   library::stop();
}

#[test]
fn search_results_can_be_played_and_paused() {
   let _lock = lock();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = |key| SpotifyPlayer.on_ui_action(UiAction::new(key, 0), &ctx);
   let found = Found {
      tracks: vec![library::Track::for_tests("Wannsee")],
      lists:  vec![list("Mix")],
      ..Found::default()
   };
   library::show_for_tests(Shelf {
      query: "wann".to_owned(),
      found: Load::Ready(found),
      ..shelf()
   });
   worker::set(None);
   click(view::PLAY_FOUND);
   click(view::PLAY_TRACK);
   assert_eq!(library::plays_for_tests(), 2);

   // Both are what is playing now, so the same buttons pause it.
   worker::set(Some(playing(Song {
      title: "Wannsee".to_owned(),
      // Spotify says something else here than in the search.
      duration_ms: 216_000,
      link: Some("spotify:track:Wannsee".to_owned()),
      context: Some("spotify:playlist:Mix".to_owned()),
      is_playing: true,
      ..song()
   })));
   click(view::PLAY_TRACK);
   assert!(!worker::current().unwrap().song().is_playing);
   click(view::PLAY_FOUND);
   assert!(worker::current().unwrap().song().is_playing);
   assert_eq!(library::plays_for_tests(), 2);

   click(view::CLEAR);
   assert!(!library::current().unwrap().is_searching());
   worker::set(None);
   library::stop();
}

#[test]
fn songs_can_only_be_changed_after_signing_in() {
   let keys = |shelf: &Shelf| click_keys(&draw(shelf, &Typing::default(), Some(&playing(song()))));
   let edit = [view::ADD, view::ADD_PLAYING, view::SIGN_IN];
   let before = keys(&shelf());
   assert!(edit.iter().all(|key| !before.contains(key)), "nobody has set it up");

   let signed_out = Shelf {
      account: Status::SignedOut,
      ..shelf()
   };
   assert!(keys(&signed_out).contains(&view::SIGN_IN));

   let mut signed_in = shelf().owned_by_me();
   signed_in.account = Status::SignedIn;
   let after = keys(&signed_in);
   assert!(after.contains(&view::ADD) && !after.contains(&view::SIGN_IN));
}

#[test]
fn asks_which_playlists_a_song_should_be_in() {
   let _lock = lock();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = |key, arg| SpotifyPlayer.on_ui_action(UiAction::new(key, arg), &ctx);
   let keys = || click_keys(&overlay::window().unwrap());
   worker::set(None);
   library::show_for_tests(shelf().owned_by_me());
   click(view::ADD, 0);
   let ui = overlay::window().unwrap();
   let texts = texts(&ui);
   for text in ["Add to playlist", "Find a playlist", "New playlist", "Your playlists"] {
      assert!(texts.contains(&text), "{text} is missing: {texts:?}");
   }
   assert!(!keys().contains(&view::SAVE), "nothing to save yet");

   click(view::CHECK, 1);
   assert!(keys().contains(&view::SAVE));
   click(view::CANCEL, 0);
   assert!(!keys().contains(&view::CHECK));
   assert_eq!(library::edits_for_tests(), 0);

   click(view::ADD, 0);
   click(view::CHECK, 1);
   click(view::SAVE, 0);
   click(view::ADD, 0);
   click(view::CREATE, 0);
   assert_eq!(library::edits_for_tests(), 2);

   // Escape only closes the picker first.
   click(view::ADD, 0);
   on_key(0x09, false, false);
   on_key(0x1B, false, false);
   assert!(overlay::is_big() && library::current().unwrap().picker.is_none());
   library::stop();
}

#[test]
fn works_without_a_mouse() {
   const TAB: usize = 0x09;
   const ENTER: usize = 0x0D;
   const LEFT: usize = 0x25;
   const RIGHT: usize = 0x27;
   let _lock = lock();
   library::show_for_tests(shelf());
   worker::set(Some(playing(Song {
      volume: Some(50),
      ..song()
   })));
   // Moves both bars on the way around.
   for _ in 0..40 {
      on_key(TAB, false, false);
      on_key(RIGHT, false, false);
   }
   let volume = worker::current().unwrap().song().volume;
   assert!(volume > Some(50), "{volume:?}");
   for _ in 0..40 {
      on_key(TAB, true, false);
      on_key(LEFT, true, true);
   }
   assert!(worker::current().unwrap().song().volume < volume);
   fields::type_or_not(false);
   assert!(on_key(ENTER, false, true), "nobody else gets it");
   overlay::on_action(UiAction::new(view::CLOSE, 0));
   worker::set(None);
   library::stop();
}
