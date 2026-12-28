use std::time::Duration;

use super::{
   super::{
      lrc,
      lrclib::Failed,
      tests::text,
   },
   *,
};

const T: u64 = 1_800_000_000_000;

fn song(title: &str) -> Song {
   Song {
      title: title.to_owned(),
      artist: "Somebody".to_owned(),
      duration_ms: 200_400,
      ..Song::default()
   }
}

/// A finder that has found lyrics for `song("one")`.
fn finished() -> Finder {
   let mut finder = Finder::new();
   finder.get(&song("one"), T);
   finder.finish(Ok(lrc::parse("[00:01.00]Hello")), T);
   finder
}

#[test]
fn waits_until_the_song_stays_the_same() {
   let mut finder = Finder::new();
   assert_eq!(finder.get(&song("one"), T), None);
   finder.get(&song("two"), T + 500);
   assert!(matches!(finder.search, Search::Planned(at) if at == T + 500 + SETTLE_MS));
   assert_eq!(finder.track.as_ref().map(|track| track.seconds), Some(200));
}

#[test]
fn searches_in_the_background() {
   let mut finder = Finder::new();
   finder.get(&song("one"), T);
   finder.go_on(T + SETTLE_MS, |_| Ok(lrc::parse("[00:01.00]Hello")));
   for _ in 0..500 {
      finder.go_on(T + SETTLE_MS, |_| panic!("only one search per song"));
      if finder.shown.is_some() {
         break;
      }
      std::thread::sleep(Duration::from_millis(10));
   }
   assert_eq!(text(finder.shown.expect("lyrics").current(1_000)), "Hello");
}

#[test]
fn keeps_the_space_while_it_searches() {
   let mut finder = finished();
   assert_eq!(
      text(finder.get(&song("one"), T + 9_000).unwrap().current(1_000)),
      "Hello"
   );
   // Nothing of the old song is left, but the player stays as high as it was.
   assert_eq!(finder.get(&song("two"), T + 9_000), Some(Arc::default()));
   finder.finish(Ok(None), T + 9_500);
   assert_eq!(finder.get(&song("two"), T + 9_600), None);
}

#[test]
fn ads_have_no_lyrics() {
   let ad = Song {
      artist: String::new(),
      ..song("Advertisement")
   };
   let mut finder = finished();
   assert_eq!(finder.get(&ad, T), None);
   assert!(matches!(finder.search, Search::Done));
}

#[test]
fn tries_again_later_but_not_forever() {
   let failed = || {
      Err(Failed {
         why:      "test".to_owned(),
         retry_ms: 30_000,
      })
   };
   let mut finder = finished();
   finder.get(&song("two"), T);
   finder.finish(failed(), T);
   assert_eq!(finder.shown, None);
   assert!(matches!(finder.search, Search::Planned(at) if at == T + 30_000));
   finder.tries_left = 0;
   finder.finish(failed(), T);
   assert!(matches!(finder.search, Search::Done));
}
