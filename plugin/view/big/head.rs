//! Cover, name and the buttons of the opened list.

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
         text,
      },
      KEEP,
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
      small_button,
      words,
   },
   states::button,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const COVER: f32 = 96.0;
const PLAY: f32 = 48.0;
/// The most that the button for saving it needs.
const KEEP_WIDTH: f32 = 110.0;

pub(super) fn head(scene: &Scene<'_>, list: &List, can_play: bool) -> Ui {
   let kind = match list.kind {
      Kind::Album => "Album",
      Kind::Artist => "Artist",
      Kind::Show => "Podcast",
      Kind::Liked | Kind::Playlist => "Playlist",
   };
   let keep = scene.shelf.is_kept(list).map(|is_kept| keep_button(list.kind, is_kept));
   let keep_width = if keep.is_some() { KEEP_WIDTH } else { 0.0 };
   let width = scene.room.name(COVER + PLAY + keep_width);
   // Podcasts often have long names.
   let title = if text::fit(list.title(), Font::HUGE.size, width) == list.title() { Font::HUGE } else { Font::LARGE };
   let lines = vec![
      words(kind, Font::SMALL, width, UiColor::Strong),
      words(list.title(), title, width, UiColor::Strong),
      words(&about(list), Font::SMALL, width, UiColor::Muted),
   ];
   let mut parts = vec![list_cover(scene.shelf, list, COVER), column(lines)];
   parts.extend(keep);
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

/// Albums are saved with a heart, everything else is followed.
fn keep_button(kind: Kind, is_kept: bool) -> Ui {
   let press = UiAction::new(KEEP, 0);
   match (kind, is_kept) {
      (Kind::Album, true) => small_button(Glyph::Heart, GREEN, press),
      (Kind::Album, false) => small_button(Glyph::HeartLine, UiColor::Muted, press),
      (_, true) => button("Following", press),
      (_, false) => button("Follow", press),
   }
}

/// Whose it is and how many songs are in it.
fn about(list: &List) -> String {
   let by = Some(list.by.clone()).filter(|by| !by.is_empty());
   let count = |count| if list.kind == Kind::Show { say_with("{} episodes", count) } else { songs(count) };
   let parts: Vec<_> = by.into_iter().chain(list.count.map(count)).collect();
   parts.join(" · ")
}

pub(super) fn songs(count: u64) -> String {
   if count == 1 { say("1 song").to_owned() } else { say_with("{} songs", count) }
}
