//! Cover, name and play button of the opened list.

use phencord_themes::{
   AlignVal,
   ElementStyle,
};

use super::{
   super::{
      super::{
         language::{
            say,
            say_with,
         },
         library::{
            Kind,
            List,
         },
         parts::Glyph,
      },
      PLAY_ALL,
      style::{
         FULL,
         boxed,
         edges,
         panel,
         px,
      },
      tokens::{
         Font,
         GREEN,
         SPACE,
      },
   },
   Scene,
   pieces::{
      column,
      list_cover,
      round_button,
      words,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const COVER: f32 = 96.0;
const PLAY: f32 = 48.0;

pub(super) fn head(scene: &Scene<'_>, list: &List, can_play: bool) -> Ui {
   let kind = match list.kind {
      Kind::Album => "Album",
      Kind::Artist => "Artist",
      Kind::Liked | Kind::Playlist => "Playlist",
   };
   let width = scene.room.name(COVER + PLAY);
   let lines = vec![
      words(kind, Font::SMALL, width, UiColor::Strong),
      words(list.title(), Font::HUGE, width, UiColor::Strong),
      words(&about(list), Font::SMALL, width, UiColor::Muted),
   ];
   let mut parts = vec![list_cover(scene.shelf, list, COVER), column(lines)];
   if can_play {
      // While it plays the button pauses it.
      let glyph = if scene.is_playing(list) { Glyph::Pause } else { Glyph::Play };
      parts.push(round_button(glyph, PLAY, GREEN, UiAction::new(PLAY_ALL, 0)));
   }
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(SPACE),
      padding: edges(SPACE, SPACE, 12.0, SPACE),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, parts))
}

/// Whose it is and how many songs are in it.
fn about(list: &List) -> String {
   let by = Some(list.by.clone()).filter(|by| !by.is_empty());
   let parts: Vec<_> = by.into_iter().chain(list.count.map(songs)).collect();
   parts.join(" · ")
}

pub(super) fn songs(count: u64) -> String {
   if count == 1 { say("1 song").to_owned() } else { say_with("{} songs", count) }
}
