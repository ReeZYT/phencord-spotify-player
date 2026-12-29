use super::{
   super::state::{
      NowPlaying,
      Position,
      Repeat,
      Song,
   },
   T,
   paused,
   playing,
   song,
};

fn at(ms: u64, at: u64) -> Option<Position> {
   Some(Position { ms, at })
}

#[test]
fn clock_keeps_running_between_reports() {
   let first = NowPlaying::update(None, song(), T + 2_000);
   assert_eq!(first.position(T + 2_000), 88_000);
   assert_eq!(first.position(T + 900_000), 222_000, "not past the end");

   // Same report again, so nothing jumps.
   let second = NowPlaying::update(Some(&first), song(), T + 4_000);
   assert_eq!(second.position(T + 4_000), 90_000);

   // Paused without a new position, so it stops where it was.
   let third = NowPlaying::update(Some(&second), paused(), T + 5_000);
   assert_eq!(third.position(T + 60_000), 91_000);

   // A new position from Spotify always wins.
   let corrected = Song {
      position: at(91_300, T + 5_100),
      ..paused()
   };
   let fourth = NowPlaying::update(Some(&third), corrected, T + 6_000);
   assert_eq!(fourth.position(T + 9_000), 91_300);
}

#[test]
fn waits_while_the_song_is_loading() {
   let with_speed = |ms, at_ms, speed| {
      Song {
         position: at(ms, at_ms),
         speed: Some(speed),
         ..song()
      }
   };
   let loading = NowPlaying::update(None, with_speed(0, T, 0), T);
   assert!(!loading.is_moving() && loading.position(T + 3_000) == 0);
   let started = NowPlaying::update(Some(&loading), with_speed(0, T + 3_000, 1_000), T + 3_000);
   assert!(started.is_moving() && started.position(T + 4_000) == 1_000);
   // Spotify mixes two songs, that one is a bit faster then.
   let mixed = NowPlaying::update(Some(&started), with_speed(1_000, T + 4_000, 1_050), T + 4_000);
   assert_eq!(mixed.position(T + 14_000), 11_500);
}

#[test]
fn new_song_starts_at_zero() {
   let next = Song {
      title: "Second".to_owned(),
      ..song()
   };
   // Spotify still reports the position of the old song here.
   let now = NowPlaying::update(Some(&playing(song())), next.clone(), T + 1_000);
   assert_eq!(now.position(T + 1_000), 0);
   assert_eq!(now.position(T + 3_000), 2_000);

   let with_position = Song {
      position: at(400, T + 1_200),
      ..next
   };
   let now = NowPlaying::update(Some(&now), with_position, T + 3_000);
   assert_eq!(now.position(T + 3_000), 2_200);
}

#[test]
fn seeking_does_not_jump_back() {
   let mut now = playing(song());
   now.seek(10_000, T + 1_000);
   assert_eq!(now.position(T + 2_000), 11_000);
   // Spotify still reports the old position.
   let now = NowPlaying::update(Some(&now), song(), T + 1_300);
   assert_eq!(now.position(T + 2_000), 11_000);
}

#[test]
fn clicks_win_until_spotify_had_time_to_react() {
   let mut now = playing(song());
   assert_eq!(now.toggle_shuffle(T), Some(true));
   assert_eq!(now.next_repeat(T), Some(Repeat::All));
   now.toggle(T);

   let soon = NowPlaying::update(Some(&now), song(), T + 300);
   assert!(!soon.song().is_playing);
   assert_eq!(soon.song().shuffle, Some(true));
   assert_eq!(soon.song().repeat, Some(Repeat::All));
   assert_eq!(soon.position(T + 7_000), 86_000);

   // Spotify never did it, so show what's really going on.
   let later = NowPlaying::update(Some(&soon), song(), T + 2_000);
   assert!(later.song().is_playing);
   assert_eq!(later.song().shuffle, Some(false));
}

#[test]
fn unmuting_goes_back_to_the_old_volume() {
   let mut now = playing(song());
   assert_eq!(now.toggle_mute(T), Some(0));
   let muted = Song {
      volume: Some(0),
      ..song()
   };
   let mut now = NowPlaying::update(Some(&now), muted.clone(), T + 5_000);
   assert_eq!(now.toggle_mute(T + 5_000), Some(66));
   assert_eq!(now.set_volume(20, T + 5_000), Some(20));
   // Spotify still reports the old one.
   let now = NowPlaying::update(Some(&now), muted.clone(), T + 5_300);
   assert_eq!(now.song().volume, Some(20));

   let mut dragged = playing(song());
   for percent in [40, 3, 0] {
      dragged.set_volume(percent, T);
   }
   assert_eq!(dragged.toggle_mute(T), Some(66), "from before the drag");

   assert_eq!(playing(muted).toggle_mute(T), Some(50), "was already muted");
   let mut fixed = playing(Song {
      volume: None,
      ..song()
   });
   assert_eq!((fixed.toggle_mute(T), fixed.set_volume(5, T)), (None, None));
}

#[test]
fn only_a_new_position_needs_no_redraw() {
   let one = playing(song());
   let moved = Song {
      position: at(90_000, T + 4_000),
      ..song()
   };
   assert!(one.looks_like(&NowPlaying::update(Some(&one), moved, T + 4_000)));

   let without_cover = Song {
      cover: None,
      ..song()
   };
   assert!(!one.looks_like(&NowPlaying::update(Some(&one), without_cover, T)));
}
