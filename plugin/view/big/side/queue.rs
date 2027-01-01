//! What plays next, and what has played.

use phencord_themes::ElementStyle;

use super::super::{
   super::{
      super::{
         language::say,
         library::{
            Load,
            Origin,
            Track,
         },
         parts::Glyph,
         scroll,
      },
      ARTISTS,
      ARTIST_QUEUED,
      MENU_QUEUED,
      PLAY_QUEUED,
      style::{
         boxed,
         edges,
         panel,
      },
      tokens::{
         Font,
         GREEN,
      },
   },
   Scene,
   pieces::{
      artists,
      column,
      cover,
      ground_of,
      heading,
      muted,
      plain_row,
      small_button,
      song_row,
      words,
   },
   scroller::{
      Row,
      scroller,
   },
   states::{
      failed,
      loading,
      paragraph,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const COVER: f32 = 40.0;
const ROW: f32 = COVER + 12.0;
const HEADING: f32 = 40.0;
/// Everything next to the title.
const REST: f32 = 128.0;
const NOTE: f32 = 72.0;
/// Spotify's other apps can do that, but it doesn't let anybody else.
const ONLY_IN_SPOTIFY: &str = "You can only reorder and remove songs in the Spotify app, it doesn't let other apps do that";

pub(super) fn queue(scene: &Scene<'_>) -> Ui {
   let width = scene.room.side;
   let queue = match &scene.shelf.queue {
      Load::Loading => return loading(8, COVER, width),
      Load::Failed(why) => return failed(why, width),
      Load::Ready(queue) => queue,
   };
   let mut rows = Vec::new();
   if let Some(now) = scene.now.filter(|now| !now.song().is_idle) {
      let song = now.song();
      rows.push(title("Now playing", width));
      rows.push(Row::new(ROW, move |_| {
         let parts = vec![
            cover(song.cover.as_ref(), COVER),
            names(&song.title, &song.artist, width - REST, GREEN, None),
         ];
         boxed(plain_row(None, parts))
      }));
   }
   let mut before = None;
   for (index, (origin, track)) in queue.upcoming.iter().enumerate() {
      if before.replace(origin) != Some(origin) {
         rows.push(title(
            match origin {
               Origin::Queue => "Next in queue",
               Origin::List => "Next up",
               Origin::Autoplay => "Similar songs after that",
            },
            width,
         ));
      }
      rows.push(entry(scene, track, index));
   }
   if queue.upcoming.is_empty() {
      rows.push(title("Next up", width));
      rows.push(Row::new(ROW, move |_| boxed(plain_row(None, vec![muted(say("Nothing"), width)]))));
   }
   rows.push(Row::new(NOTE, move |_| note(width)));
   if !queue.recent.is_empty() {
      rows.push(title("Recently played", width));
      let first = queue.upcoming.len();
      rows.extend(queue.recent.iter().zip(first..).map(|(track, index)| entry(scene, track, index)));
   }
   scroller(scene, scroll::SIDE, width, "phencord-player-queue", &rows)
}

fn title<'a>(text: &'static str, width: f32) -> Row<'a> {
   Row::new(HEADING, move |_| heading(text, width - 16.0))
}

fn note(width: f32) -> Ui {
   let look = ElementStyle {
      padding: edges(8.0, 8.0, 0.0, 8.0),
      ..ElementStyle::default()
   };
   let text = paragraph(ONLY_IN_SPOTIFY, Font::TINY, width - 40.0, UiColor::Muted);
   boxed(panel(look, vec![text]))
}

/// `index` is the position in the queue, `None` for the song that plays.
fn names(title: &str, artist: &str, width: f32, color: UiColor, index: Option<u64>) -> Ui {
   let artist = match index {
      Some(index) if !artist.is_empty() => {
         artists(artist, Font::SMALL, width, UiColor::Muted, |artist| UiAction::new(ARTIST_QUEUED, index * ARTISTS + artist))
      },
      _ => muted(artist, width),
   };
   column(vec![words(title, Font::TITLE, width, color), artist])
}

pub(super) fn entry<'a>(scene: &'a Scene<'a>, track: &'a Track, index: usize) -> Row<'a> {
   Row::new(ROW, move |is_hovered| {
      let menu = UiAction::new(MENU_QUEUED, index as u64);
      let link = track.uri.starts_with("spotify:track:").then_some(index as u64);
      let parts = vec![
         cover(scene.shelf.cover(track.cover_url.as_ref()), COVER),
         names(&track.title, &track.artist, scene.room.side - REST, UiColor::Strong, link),
         small_button(Glyph::Dots, UiColor::Muted, menu),
      ];
      song_row(UiAction::new(PLAY_QUEUED, index as u64), menu, ground_of(false, is_hovered), parts)
   })
}
