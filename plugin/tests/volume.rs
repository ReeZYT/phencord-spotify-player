//! The volume slider and its mute button.

use super::{
   super::{
      library,
      on_wheel,
      overlay,
      parts::Glyph,
      state::Song,
      view::{
         self,
         Looks,
      },
      scroll,
      volume,
      worker,
   },
   T,
   lock,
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

fn percent() -> Option<u8> {
   worker::current().unwrap().song().volume
}

fn play_with(volume: Option<u8>) {
   worker::set(Some(playing(Song {
      volume,
      ..song()
   })));
}

#[test]
fn the_wheel_changes_the_volume_below_the_mouse() {
   let _lock = lock();
   library::stop();
   play_with(Some(50));
   volume::hover(false);
   assert!(!on_wheel(1.0), "Discord scrolls");
   volume::hover(true);
   assert!(on_wheel(1.0) && percent() == Some(55));
   assert!(on_wheel(-3.0) && percent() == Some(40));
   // Touchpads send small steps.
   for _ in 0..8 {
      assert!(on_wheel(0.125));
   }
   assert_eq!(percent(), Some(45));
   assert!(on_wheel(30.0) && percent() == Some(100));
   assert!(on_wheel(1.0) && percent() == Some(100), "nothing behind it scrolls either");
   assert!(on_wheel(-30.0) && percent() == Some(0));
   // Not every device has a volume.
   play_with(None);
   assert!(!on_wheel(1.0));
   volume::hover(false);
   worker::set(None);
}

#[test]
fn the_wheel_works_in_the_big_player_too() {
   let _lock = lock();
   play_with(Some(50));
   library::show_for_tests(super::big::shelf());
   let mouse = |area, is_there: bool| scroll::on_mouse(area, [100.0, 28.0], is_there.then_some([5.0, 5.0]), 0.0);
   mouse(scroll::LISTS, true);
   // The small player behind it doesn't count.
   volume::hover(true);
   assert!(on_wheel(1.0) && percent() == Some(50), "the list scrolls");
   mouse(scroll::LISTS, false);
   mouse(scroll::VOLUME, true);
   assert!(on_wheel(1.0) && percent() == Some(55));
   mouse(scroll::VOLUME, false);
   assert!(on_wheel(1.0) && percent() == Some(55));
   volume::hover(false);
   overlay::give_up();
   scroll::forget();
   library::stop();
   worker::set(None);
}
