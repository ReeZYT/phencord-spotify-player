//! The current song at the bottom: what it is, the buttons, and the volume.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
   JustifyVal,
   LengthVal,
};

use super::{
   super::{
      super::{
         effects::BarStyle,
         parts::{
            Area,
            Glyph,
            Panel,
         },
         preferences,
         scroll,
         state::{
            NowPlaying,
            Song,
         },
         text,
      },
      ADD_PLAYING,
      ALBUM_PLAYING,
      ARTISTS,
      ARTIST_PLAYING,
      Looks,
      MENU_PLAYING,
      TOGGLE,
      bar::bar_with_mouse,
      buttons::{
         controls,
         devices,
      },
      style::{
         FULL,
         ZERO,
         boxed,
         edges,
         panel,
         px,
      },
      title,
      tokens::{
         Font,
         GAP,
         WHITE,
      },
      volume::volume,
   },
   Scene,
   pieces::{
      SMALL_BUTTON,
      add_button,
      artists,
      cover,
      round_button,
      small_button,
      words,
   },
   side::switches,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const COVER: f32 = 56.0;
/// Both sides are equally wide, that keeps the buttons in the middle.
const SIDE: f32 = 344.0;
const NARROW_SIDE: f32 = 210.0;
const VOLUME: f32 = 120.0;
const NARROW_VOLUME: f32 = 28.0;
const TIME: f32 = 44.0;

pub(super) fn playing(scene: &Scene<'_>, now: &NowPlaying) -> Ui {
   let song = now.song();
   let mut middle = Vec::new();
   if song.can_control {
      let glyph = if song.is_playing { Glyph::Pause } else { Glyph::Play };
      let toggle = round_button(glyph, 34.0, WHITE, UiAction::new(TOGGLE, 0));
      middle.push(controls(now, toggle, 10.0));
   }
   if song.duration_ms > 0 {
      middle.push(time_row(now, scene.time));
   }
   let column = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      align_items: Some(AlignVal::Center),
      row_gap: px(4.0),
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(8.0),
      padding: edges(2.0, 8.0, 2.0, 8.0),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      title(scene, now),
      boxed(panel(column, middle)),
      right(scene, now),
   ]))
}

fn side(width: f32, justify: JustifyVal, children: Vec<Ui>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(justify),
      column_gap: px(4.0),
      width: px(width),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, children))
}

const fn width_of_sides(scene: &Scene<'_>) -> f32 {
   if scene.room.is_narrow { NARROW_SIDE } else { SIDE }
}

fn title(scene: &Scene<'_>, now: &NowPlaying) -> Ui {
   let song = now.song();
   let width = width_of_sides(scene);
   let space = width - COVER - 2.0 * SMALL_BUTTON - GAP - 8.0;
   let lines = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      flex_shrink: Some(1.0),
      min_width: ZERO,
      margin: edges(0.0, 0.0, 0.0, GAP - 4.0),
      ..ElementStyle::default()
   };
   let mut parts = vec![
      cover(song.cover.as_ref(), COVER),
      boxed(panel(lines, vec![
         linked_title(song, Font::BUTTON, space, 0),
         artists_of(song, Font::TINY, space, 0),
      ])),
   ];
   if let Some(link) = &song.link {
      if scene.shelf.can_add() {
         let is_saved = scene.shelf.is_saved(link);
         parts.push(add_button(is_saved, UiAction::new(ADD_PLAYING, 0)));
      }
      parts.push(small_button(Glyph::Dots, UiColor::Muted, UiAction::new(MENU_PLAYING, 0)));
   }
   side(width, JustifyVal::Start, parts)
}

/// `place` is 0 for the one at the bottom and 1 for the one on the right.
pub(super) fn linked_title(song: &Song, font: Font, width: f32, place: u64) -> Ui {
   let title = title::title(&song.title, font, width);
   if !has_links(song) {
      return title;
   }
   let look = ElementStyle {
      min_width: ZERO,
      ..ElementStyle::default()
   };
   let link = boxed(Panel {
      press: Some(UiAction::new(ALBUM_PLAYING, place)),
      is_link: true,
      ..panel(look.clone(), vec![title])
   });
   boxed(panel(look, vec![link]))
}

pub(super) fn artists_of(song: &Song, font: Font, width: f32, place: u64) -> Ui {
   if song.artist.is_empty() || !has_links(song) {
      return words(&song.artist, font, width, UiColor::Muted);
   }
   artists(&song.artist, font, width, UiColor::Muted, |artist| {
      UiAction::new(ARTIST_PLAYING, place * ARTISTS + artist)
   })
}

/// Podcasts and files have no artist.
fn has_links(song: &Song) -> bool {
   song.link.as_ref().is_some_and(|link| link.starts_with("spotify:track:"))
}

/// The bar with the current time and the length next to it.
fn time_row(now: &NowPlaying, time: u64) -> Ui {
   let style = preferences::current().bar;
   let label = |ms, side| {
      let look = ElementStyle {
         justify_content: Some(side),
         width: px(TIME),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      boxed(panel(look, vec![words(&text::time(ms), Font::TINY, 2.0 * TIME, UiColor::Muted)]))
   };
   let middle = ElementStyle {
      flex_grow: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(8.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      label(now.position(time), JustifyVal::End),
      boxed(Panel {
         area: Some(Area {
            index: scroll::BAR,
            width: 0.0,
         }),
         ..panel(middle, vec![bar_with_mouse(now, time, style, scroll::pointer())])
      }),
      label(now.song().duration_ms, JustifyVal::Start),
   ]))
}

fn right(scene: &Scene<'_>, now: &NowPlaying) -> Ui {
   let is_narrow = scene.room.is_narrow;
   let mut parts: Vec<Ui> = devices(now).into_iter().collect();
   parts.extend(switches(scene));
   let looks = Looks {
      album:       false,
      folded:      false,
      lyrics_rows: 1,
      volume_open: !is_narrow,
      big:         true,
      bar:         BarStyle::Normal,
      activity:    None,
      saved:       None,
   };
   if let Some(volume) = volume(now, looks) {
      let look = ElementStyle {
         width: px(if is_narrow { NARROW_VOLUME } else { VOLUME }),
         height: Some(LengthVal::DevicePx(28.0)),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      parts.push(boxed(panel(look, vec![volume])));
   }
   side(width_of_sides(scene), JustifyVal::End, parts)
}
