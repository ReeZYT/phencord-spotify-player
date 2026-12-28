use std::sync::Arc;

use super::{
   super::{
      lyrics::tests::from_lrc,
      state::{
         Position,
         Song,
      },
   },
   *,
};

#[test]
fn updates_right_after_every_second() {
   assert_eq!(until_next_second(4_000), Duration::from_millis(1_020));
   assert_eq!(until_next_second(4_400), Duration::from_millis(620));
   assert_eq!(until_next_second(4_990), Duration::from_millis(200));
}

#[test]
fn updates_when_the_next_word_starts() {
   let song = Song {
      is_playing: true,
      duration_ms: 60_000,
      position: Some(Position { ms: 4_100, at: 1 }),
      lyrics: Some(Arc::new(from_lrc("[00:04.30]One"))),
      ..Song::default()
   };
   let now = NowPlaying::update(None, song, 1);
   assert_eq!(until_next_word(&now, 1), Some(Duration::from_millis(205)));
   assert_eq!(until_next_word(&now, 301), None);
}

#[test]
fn commands_stay_in_order_until_the_plugin_is_off() {
   let _lock = super::super::tests::lock();
   let generation = next_generation();
   assert_eq!(wait(generation, Duration::ZERO), Some(vec![]));

   send(Command::Next);
   send(Command::Seek(7));
   assert_eq!(
      wait(generation, Duration::from_secs(60)),
      Some(vec![Command::Next, Command::Seek(7)])
   );

   // Clicking around on the slider, only where it ends up matters.
   for command in [Command::Volume(10), Command::Volume(30), Command::Next, Command::Volume(40)] {
      send(command);
   }
   assert_eq!(
      wait(generation, Duration::ZERO),
      Some(vec![Command::Volume(30), Command::Next, Command::Volume(40)])
   );

   for _ in 0..40 {
      send(Command::Toggle);
   }
   assert_eq!(
      wait(generation, Duration::ZERO).map(|c| c.len()),
      Some(MAX_COMMANDS)
   );

   send(Command::Next);
   stop();
   assert_eq!(wait(generation, Duration::from_secs(60)), None);
}
