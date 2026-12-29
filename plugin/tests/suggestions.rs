//! The third state of the shuffle button.

use phencord_common::PhencordConfig;

use super::{
   super::{
      SPEC,
      SpotifyPlayer,
      library,
      source::now_ms,
      state::Song,
      suggestions,
      view,
      worker,
   },
   lock,
   playing,
   song,
};
use crate::plugins::api::{
   NativePlugin as _,
   PluginContext,
   UiAction,
};

fn from_playlist(title: &str) -> Song {
   Song {
      title: title.to_owned(),
      context: Some("spotify:playlist:party".to_owned()),
      shuffle: Some(true),
      ..song()
   }
}

fn click() -> (Option<bool>, bool) {
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   SpotifyPlayer.on_ui_action(UiAction::new(view::SHUFFLE, 0), &ctx);
   let now = worker::current().unwrap();
   (now.song().shuffle, now.song().is_smart)
}

#[test]
fn shuffle_has_three_states_in_a_playlist() {
   let _lock = lock();
   library::stop();
   worker::set(Some(playing(from_playlist("a"))));
   assert_eq!(click(), (Some(true), true));
   assert_eq!(library::suggestions_for_tests(), 1);
   assert_eq!(click(), (Some(false), false));
   assert_eq!(click(), (Some(true), false));

   // Nothing to go by without a playlist.
   worker::set(Some(playing(Song {
      shuffle: Some(true),
      ..song()
   })));
   assert_eq!(click(), (Some(false), false));
   worker::set(None);
   library::stop();
}

#[test]
fn suggests_every_fourth_song_until_shuffle_is_off() {
   let _lock = lock();
   library::stop();
   let time = now_ms();
   worker::set(Some(playing(from_playlist("a"))));
   assert!(suggestions::turn_on());
   library::stop();
   let play = |title: &str, shuffle, time| {
      let mut song = Song {
         shuffle: Some(shuffle),
         ..from_playlist(title)
      };
      suggestions::follow(&mut song, time);
      (song.is_smart, library::suggestions_for_tests())
   };
   // Spotify doesn't know about the click yet.
   assert_eq!(play("a", false, time), (true, 0));
   for title in ["b", "b", "c", "d"] {
      assert_eq!(play(title, true, time), (true, 0));
   }
   assert_eq!(play("e", true, time), (true, 1));
   // Turned off on the phone.
   assert_eq!(play("e", false, time + 60_000), (false, 1));
   assert_eq!(play("f", true, time + 60_000), (false, 1));
   worker::set(None);
   library::stop();
}
