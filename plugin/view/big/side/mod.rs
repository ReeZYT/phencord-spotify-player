//! The right side: the song that plays, its lyrics, the queue, your friends, or
//! more about the sound.

mod friends;
pub(super) mod info;
mod lyrics;
mod playing;
mod queue;

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
};

use super::{
   super::{
      super::{
         language::say,
         library::Side,
         parts::Glyph,
      },
      BIG_LYRICS,
      CLOSE_SIDE,
      SIDE,
      buttons::button,
      style::{
         FULL,
         boxed,
         edges,
         panel,
         px,
      },
      tokens::{
         Font,
         SPACE,
      },
   },
   Scene,
   pane,
   pieces::{
      rest,
      words,
   },
   search::cross,
   states::empty,
};
use crate::plugins::api::Ui;

const HEAD: f32 = 48.0;
const BUTTON: f32 = 32.0;

const fn name(side: Side) -> &'static str {
   match side {
      Side::Playing => "Now playing",
      Side::Lyrics => "Lyrics",
      Side::Queue => "Queue",
      Side::Friends => "Friends",
      Side::Info => "Sound and device",
   }
}

/// The buttons that open and close it, for the row at the bottom.
pub(super) fn switches(scene: &Scene<'_>) -> Vec<Ui> {
   // There's nothing new in it if it would cover the songs.
   let is_useful = |side: &Side| *side != Side::Playing || scene.can_show_song();
   let sides = Side::ALL.into_iter().zip(0..).filter(|(side, _)| is_useful(side));
   sides
      .map(|(side, index)| {
         let glyph = match side {
            Side::Playing => Glyph::Playing,
            Side::Lyrics => Glyph::Lyrics,
            Side::Queue => Glyph::Queue,
            Side::Friends => Glyph::Friends,
            Side::Info => Glyph::Info,
         };
         button(SIDE + index, 0, glyph, name(side), scene.shelf.side == Some(side), BUTTON)
      })
      .collect()
}

/// `None` while it's closed.
pub(super) fn side(scene: &Scene<'_>) -> Option<Ui> {
   let width = scene.room.side;
   let side = scene.shelf.side.filter(|_| width > 0.0)?;
   let now = scene.now.filter(|now| !now.song().is_idle);
   let content = match (side, now) {
      (Side::Queue, _) => queue::queue(scene),
      (Side::Friends, _) => friends::friends(scene),
      (Side::Info, _) => info::info(scene),
      (_, None) => empty(Glyph::Playing, "Nothing is playing", "Pick a song to start", width),
      (Side::Playing, Some(now)) => playing::playing(scene, now),
      (Side::Lyrics, Some(now)) => lyrics::lyrics(scene, now),
   };
   let mut parts = Vec::new();
   if let Some(cover) = now.and_then(|now| now.song().cover.as_ref()) {
      if matches!(side, Side::Playing | Side::Lyrics) {
         parts.push(playing::glow(cover, width));
      }
   }
   let can_grow = now.is_some_and(|now| now.song().lyrics.is_some()) && matches!(side, Side::Playing | Side::Lyrics);
   parts.extend([head(name(side), CLOSE_SIDE, can_grow, width), content]);
   let look = ElementStyle {
      width: px(width),
      flex_shrink: Some(0.0),
      position: Some(phencord_themes::PositionVal::Relative),
      ..ElementStyle::default()
   };
   Some(pane(look, parts))
}

/// The lyrics in the middle, as large as possible.
pub(super) fn big_lyrics(scene: &Scene<'_>) -> Vec<Ui> {
   let width = scene.room.songs;
   let now = scene.now.filter(|now| !now.song().is_idle);
   let mut parts = Vec::new();
   if let Some(cover) = now.and_then(|now| now.song().cover.as_ref()) {
      parts.push(playing::glow(cover, width));
   }
   let title = now.map_or_else(|| say("Lyrics").to_owned(), |now| format!("{} · {}", now.song().title, now.song().artist));
   parts.push(head(&title, BIG_LYRICS, false, width));
   parts.push(now.map_or_else(
      || empty(Glyph::Playing, "Nothing is playing", "Pick a song to start", width),
      |now| lyrics::big(scene, now),
   ));
   parts
}

/// `can_grow` adds a button for the large lyrics.
fn head(title: &str, close: u32, can_grow: bool, width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      width: FULL,
      height: px(HEAD),
      padding: edges(0.0, 8.0, 0.0, SPACE),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let title = words(say(title), Font::HEADING, width - 110.0, crate::plugins::api::UiColor::Strong);
   let mut buttons = Vec::new();
   if can_grow {
      buttons.push(button(BIG_LYRICS, 0, Glyph::Expand, "Large lyrics", false, 28.0));
   }
   buttons.push(cross("Close", close, 0, 28.0));
   let buttons = boxed(panel(ElementStyle::default(), buttons));
   boxed(panel(look, vec![title, rest(Some(buttons), JustifyVal::End)]))
}
