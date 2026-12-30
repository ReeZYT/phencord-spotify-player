//! The song that plays with its cover as large as possible.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   FlexDir,
   JustifyVal,
   PositionVal,
};

use super::super::{
   super::{
      super::{
         cover,
         parts::{
            Glyph,
            Panel,
            Part,
         },
         scroll,
         state::NowPlaying,
      },
      ADD_PLAYING,
      LIKE,
      MENU_PLAYING,
      SIDE,
      lyrics,
      style::{
         FULL,
         ZERO,
         boxed,
         edges,
         panel,
         px,
         round,
      },
      title,
      tokens::{
         Font,
         GAP,
         GREEN,
         SPACE,
         ground,
         radius,
      },
   },
   Scene,
   pieces::{
      SMALL_BUTTON,
      add_button,
      column,
      picture,
      small_button,
      words,
   },
   room::MARGIN,
   scroller::{
      Row,
      scroller,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

/// The lines of lyrics below the song.
const LINES: usize = 4;
const LARGEST_COVER: f32 = 420.0;
const TITLE: f32 = 84.0;

/// The colors of the cover behind everything, strongest at the top.
pub(super) fn glow(path: &str, width: f32) -> Ui {
   let size = width * 1.5;
   let look = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top: ZERO,
         left: px((width - size) / 2.0),
         ..EdgeLengths::default()
      },
      ..ElementStyle::default()
   };
   let glow = Part::Glow {
      path: cover::glow(path),
      size,
   };
   boxed(panel(look, vec![glow.into()]))
}

pub(super) fn playing(scene: &Scene<'_>, now: &NowPlaying) -> Ui {
   let width = scene.room.side;
   // The space next to the rows is part of the space around the cover.
   let cover_side = (width - 2.0 * SPACE).min(LARGEST_COVER);
   let mut rows = vec![
      Row::new(cover_side + 4.0, move |_| large_cover(now, cover_side)),
      Row::new(TITLE, move |_| title(scene, now, cover_side)),
   ];
   let height = lyrics::height(LINES) + 2.0 * GAP;
   if now.song().lyrics.is_some() {
      rows.push(Row::new(height, move |is_hovered| some_lyrics(scene, now, cover_side, is_hovered)));
   }
   scroller(scene, scroll::SIDE, width, "phencord-player-playing", &rows)
}

fn large_cover(now: &NowPlaying, side: f32) -> Ui {
   let path = now.song().cover.as_ref().map(|path| cover::large(path));
   let look = ElementStyle {
      justify_content: Some(JustifyVal::Center),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![picture(path.as_ref(), side, radius::PANE)]))
}

fn title(scene: &Scene<'_>, now: &NowPlaying, width: f32) -> Ui {
   let shelf = scene.shelf;
   let song = now.song();
   let mut buttons = Vec::new();
   if let Some(link) = song.link.as_ref().filter(|link| link.starts_with("spotify:track:")) {
      if let Some(is_liked) = shelf.is_liked(link) {
         let (glyph, color) = if is_liked { (Glyph::Heart, GREEN) } else { (Glyph::HeartLine, UiColor::Muted) };
         buttons.push(small_button(glyph, color, UiAction::new(LIKE, 0)));
      }
      if shelf.can_add() {
         buttons.push(add_button(shelf.is_saved(link), UiAction::new(ADD_PLAYING, 1)));
      }
      buttons.push(small_button(Glyph::Dots, UiColor::Muted, UiAction::new(MENU_PLAYING, 1)));
   }
   let width = width - buttons.len() as f32 * (SMALL_BUTTON + 4.0) - GAP;
   let lines = column(vec![
      title::title(&song.title, Font::LARGE, width),
      words(&song.artist, Font::TEXT, width, UiColor::Muted),
      words(&song.album, Font::TINY, width, UiColor::Muted),
   ]);
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(4.0),
      width: FULL,
      height: FULL,
      padding: edges(0.0, SPACE - MARGIN, 0.0, SPACE - MARGIN),
      ..ElementStyle::default()
   };
   let mut parts = vec![lines];
   parts.extend(buttons);
   boxed(panel(look, parts))
}

/// A click on it opens all of them.
fn some_lyrics(scene: &Scene<'_>, now: &NowPlaying, width: f32, is_hovered: bool) -> Ui {
   let strength = if is_hovered { ground::CHOSEN } else { ground::HOVER };
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      flex_grow: Some(1.0),
      height: FULL,
      margin: edges(0.0, SPACE - MARGIN, 0.0, SPACE - MARGIN),
      padding: edges(4.0, GAP, GAP, GAP),
      corner_radii: round(radius::PANE),
      ..ElementStyle::default()
   };
   let lyrics = lyrics::lyrics(now, scene.time, LINES, width - 2.0 * GAP);
   boxed(Panel {
      press: Some(UiAction::new(SIDE + 1, 0)),
      ground: Some((UiColor::Muted, strength)),
      ..panel(look, lyrics.into_iter().collect())
   })
}
