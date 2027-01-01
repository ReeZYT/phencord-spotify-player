//! The song that plays with its cover as large as possible.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   FlexDir,
   JustifyVal,
   PositionVal,
};

use super::queue;
use super::super::{
   super::{
      super::{
         cover,
         language::say,
         library::List,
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
      OPEN_SOURCE,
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
      ground_of,
      heading,
      picture,
      small_button,
      words,
   },
   playing::{
      artists_of,
      linked_title,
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
const SOURCE: f32 = 46.0;
const HEADING: f32 = 40.0;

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
   let mut rows = Vec::new();
   if let Some(list) = scene.shelf.source_of(now.song()) {
      rows.push(Row::new(SOURCE, move |is_hovered| source(list, cover_side, is_hovered)));
   }
   rows.extend([
      Row::new(cover_side + 4.0, move |_| large_cover(now, cover_side)),
      Row::new(TITLE, move |_| title(scene, now, cover_side)),
   ]);
   let height = lyrics::height(LINES) + 2.0 * GAP;
   if now.song().lyrics.is_some() {
      rows.push(Row::new(height, move |is_hovered| some_lyrics(scene, now, cover_side, is_hovered)));
   }
   let next = scene.shelf.queue.ready().and_then(|queue| queue.upcoming.first());
   if let Some((_, track)) = next {
      rows.push(Row::new(HEADING, move |_| heading("Next up", width - 16.0)));
      rows.push(queue::entry(scene, track, 0));
   }
   scroller(scene, scroll::SIDE, width, "phencord-player-playing", &rows)
}

/// The playlist, album or artist that the song is played from.
fn source(list: &List, width: f32, is_hovered: bool) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      width: FULL,
      height: px(SOURCE - 8.0),
      padding: edges(2.0, SPACE - MARGIN, 0.0, SPACE - MARGIN),
      corner_radii: round(radius::ROW),
      ..ElementStyle::default()
   };
   boxed(Panel {
      press: Some(UiAction::new(OPEN_SOURCE, 0)),
      ground: ground_of(false, is_hovered),
      ..panel(look, vec![
         words(say("Plays from"), Font::TINY, width, UiColor::Muted),
         words(list.title(), Font::BUTTON, width, UiColor::Strong),
      ])
   })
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
      linked_title(song, Font::LARGE, width, 1),
      artists_of(song, Font::TEXT, width, 1),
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
