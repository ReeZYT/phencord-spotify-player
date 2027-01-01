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

/// Width of the title, the album and when it was added. A podcast has no albums, and only
/// playlists know when that was.
pub(super) fn texts(scene: &Scene<'_>) -> [f32; 3] {
   let [title, album, added] = scene.room.texts(has_added(scene));
   if is_podcast(scene) { [title + album, 0.0, 0.0] } else { [title, album, added] }
}

fn has_added(scene: &Scene<'_>) -> bool {
   scene.shelf.can_sort() && scene.shelf.tracks().iter().any(|track| !track.added.is_empty())
}

pub(super) fn is_podcast(scene: &Scene<'_>) -> bool {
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
