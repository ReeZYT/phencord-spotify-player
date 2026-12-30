//! The heart and the plus of the small player, while the big one is closed.

use phencord_common::PhencordConfig;

use super::{
   super::{
      SPEC,
      SpotifyPlayer,
      fade,
      library,
      on_key,
      fields,
      overlay,
      parts::Glyph,
      state::Song,
      view::{
         self,
         Looks,
      },
      worker,
   },
   T,
   big::shelf,
   lock,
   playing,
   song,
   view::{
      OPEN,
      click_keys,
      icons,
      texts,
   },
};
use crate::plugins::api::{
   NativePlugin as _,
   PluginContext,
   UiAction,
};

#[test]
fn has_a_heart_and_a_plus_after_signing_in() {
   let with = |is_liked, is_in_playlist, folded| {
      let looks = Looks {
         saved: Some(library::Saved { is_liked, is_in_playlist }),
         folded,
         ..OPEN
      };
      view::player(&playing(song()), T, looks)
   };
   let keys = click_keys(&with(Some(false), false, false));
   assert_eq!(keys[..5], [view::OPEN, view::EXPAND, view::FOLD, view::LIKE, view::ADD_PLAYING]);
   assert!(!click_keys(&with(Some(false), false, true)).contains(&view::LIKE), "no space while folded");
   assert!(icons(&playing(song())).iter().all(|(glyph, _)| *glyph != Glyph::HeartLine), "nobody is signed in");
}

#[test]
fn asks_for_playlists_without_the_big_player() {
   let _lock = lock();
   fade::finish();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = |key, arg| SpotifyPlayer.on_ui_action(UiAction::new(key, arg), &ctx);
   let song = Song {
      link: Some("spotify:track:1".to_owned()),
      ..song()
   };
   worker::set(Some(playing(song.clone())));
   library::show_for_tests(shelf().owned_by_me());
   library::set_open(false);
   assert_eq!(library::saved(&song).map(|saved| saved.is_in_playlist), Some(false));
   assert!(!overlay::has_window() && !overlay::takes_keys());

   click(view::ADD_PLAYING, 0);
   assert!(overlay::has_window() && overlay::takes_keys() && fields::is_typing() && !overlay::is_big());
   let ui = overlay::window().unwrap();
   assert!(texts(&ui).contains(&"Add to playlist") && texts(&ui).contains(&"Party"));
   assert!(!click_keys(&ui).contains(&view::CLOSE), "the big player isn't there");
   click(view::CHECK, 1);
   click(view::SAVE, 0);
   assert_eq!(library::edits_for_tests(), 1);
   assert!(!overlay::has_window() && !fields::is_typing());

   click(view::ADD_PLAYING, 0);
   assert!(on_key(0x1B, false, false) && !overlay::has_window());
   worker::set(None);
   library::stop();
   assert_eq!(library::saved(&song), None);
}
