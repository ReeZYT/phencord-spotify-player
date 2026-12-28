//! The volume slider and its mute button.

use super::{
   super::{
      parts::Glyph,
      state::Song,
      view::{
         self,
         Looks,
      },
   },
   T,
   playing,
   song,
   view::{
      OPEN,
      click_keys,
      icons,
   },
};

#[test]
fn the_speaker_shows_when_it_is_muted() {
   let speaker = |volume| {
      let now = playing(Song {
         volume: Some(volume),
         ..song()
      });
      icons(&now).last().map(|icon| icon.0)
   };
   assert_eq!(speaker(0), Some(Glyph::Muted));
   assert_eq!(speaker(1), Some(Glyph::Volume));
}

#[test]
fn the_slider_is_only_there_when_open() {
   let has_slider = |volume_open| {
      let ui = view::player(&playing(song()), T, Looks {
         volume_open,
         ..OPEN
      });
      click_keys(&ui).contains(&view::VOLUME)
   };
   assert!(!has_slider(false));
   assert!(has_slider(true));
}
