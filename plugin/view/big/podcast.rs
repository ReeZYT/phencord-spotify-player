//! What is different in the middle while a podcast is opened.

use super::{
   super::super::{
      language::{
         date,
         say,
         say_with,
      },
      library::{
         Episode,
         Kind,
         Page,
         Track,
      },
   },
   Scene,
};

/// Width of the title and the album. A podcast has no albums.
pub(super) fn texts(scene: &Scene<'_>) -> [f32; 2] {
   let [title, album] = scene.room.texts();
   if is_podcast(scene) { [title + album, 0.0] } else { [title, album] }
}

fn is_podcast(scene: &Scene<'_>) -> bool {
   let opened = scene.shelf.opened.as_ref().filter(|_| scene.shelf.page() == Page::Opened);
   opened.is_some_and(|(list, _)| list.kind == Kind::Show)
}

/// The artist, or for an episode when it came out and how much of it is left.
pub(super) fn second_line(scene: &Scene<'_>, track: &Track) -> String {
   let Some(episode) = track.episode.as_ref().filter(|_| is_podcast(scene)) else {
      return track.artist.clone();
   };
   let left = track.duration_ms.saturating_sub(episode.heard_ms).div_ceil(60_000);
   let left = match episode {
      Episode { is_finished: true, .. } => Some(say("Played").to_owned()),
      Episode { heard_ms: 0, .. } => None,
      _ => Some(say_with("{} min left", left)),
   };
   [Some(date(&episode.released)), left].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}
