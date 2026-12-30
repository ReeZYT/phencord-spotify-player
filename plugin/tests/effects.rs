//! The styles for the bar of the song.

use phencord_themes::LengthVal;

use super::{
   super::{
      effects::BarStyle,
      parts::Part,
      state::{
         Position,
         Song,
      },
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
      all,
      click_keys,
      part,
   },
};
use crate::plugins::api::Ui;

fn player(bar: BarStyle, ms: u64) -> Ui {
   let song = Song {
      position: Some(Position { ms, at: T }),
      ..song()
   };
   view::player(&playing(song), T, Looks { bar, ..OPEN })
}

#[test]
fn every_style_can_be_clicked() {
   for bar in BarStyle::ALL {
      assert!(click_keys(&player(bar, 86_000)).contains(&view::SEEK), "{bar:?}");
   }
}

#[test]
fn only_the_curved_ones_need_pictures() {
   let has_pictures = |bar| {
      let ui = player(bar, 86_000);
      all(&ui).into_iter().any(|ui| matches!(part(ui), Some(Part::Shape { .. })))
   };
   assert_eq!(BarStyle::ALL.map(has_pictures), [false, true, true, false]);
}

#[test]
fn works_at_the_start_and_at_the_end() {
   for bar in BarStyle::ALL {
      for ms in [0, 1, 221_999, 222_000] {
         let ui = player(bar, ms);
         let widths = all(&ui).into_iter().filter_map(|ui| {
            match part(ui) {
               Some(Part::Panel(panel)) => panel.look.width,
               _ => None,
            }
         });
         for width in widths {
            if let LengthVal::Fraction(width) = width {
               assert!((0.0..=1_000.0).contains(&width), "{bar:?} at {ms}: {width}");
            }
         }
      }
   }
}
