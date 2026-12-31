use std::time::Duration;

use super::{
   super::motion::{
      self,
      DIALOG,
      Feel,
      Look,
      MESSAGE,
      Motion,
      Style,
   },
   FEEL,
};

fn run(motion: Motion, feel: Feel) -> Vec<Look> {
   (0..2000).map_while(|ms| motion.after(Duration::from_millis(ms), Duration::ZERO, feel)).collect()
}

#[test]
fn comes_in_smoothly_and_ends_in_place() {
   for pace in ["fast", "normal", "slow"] {
      let looks = run(MESSAGE, Feel { style: Style::Smooth, pace: motion::pace(pace) });
      assert_eq!(looks[0], Look { shift: [0.0, 22.0], opacity: 0.0 });
      for two in looks.windows(2) {
         assert!(two[1].shift[1] <= two[0].shift[1], "{pace}: goes back");
         assert!(two[1].opacity >= two[0].opacity, "{pace}: flickers");
         assert!(two[0].shift[1] - two[1].shift[1] < 0.5, "{pace}: jumps");
      }
      let last = looks.last().unwrap();
      assert!(last.shift[1] < 0.01 && last.opacity == 1.0, "{pace}: {last:?}");
   }
}

#[test]
fn bounces_a_bit_over_the_end() {
   let looks = run(MESSAGE, Feel { style: Style::Bouncy, pace: 1.0 });
   let furthest = looks.iter().map(|look| look.shift[1]).fold(0.0, f32::min);
   assert!((-2.5..-1.5).contains(&furthest), "{furthest}");
   assert!(looks.last().unwrap().shift[1].abs() < 0.05);
}

#[test]
fn only_fades_when_you_want_that() {
   let feel = Feel { style: Style::Fade, pace: 1.0 };
   assert!(run(MESSAGE, feel).iter().all(|look| look.shift == [0.0, 0.0]));
   assert_eq!(run(DIALOG, feel), [], "Discord fades this one already");
}

#[test]
fn a_faster_pace_takes_less_time() {
   let ms = |pace| run(MESSAGE, Feel { pace: motion::pace(pace), ..FEEL }).len();
   assert_eq!([ms("fast"), ms("normal"), ms("slow")], [195, 300, 510]);
}

#[test]
fn unknown_settings_are_the_normal_ones() {
   assert_eq!(Style::from_setting(""), Style::Smooth);
   assert_eq!(motion::pace("?"), 1.0);
}
