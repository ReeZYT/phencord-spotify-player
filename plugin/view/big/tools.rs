//! The row above the songs of a playlist: looks for songs in it and sorts them.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
};

use super::{
   super::{
      super::{
         language::say,
         library::{
            self,
            SortBy,
         },
         parts::{
            Glyph,
            Panel,
         },
      },
      CLEAR_FILTER,
      FILTER,
      SORT,
      style::{
         FULL,
         boxed,
         edges,
         panel,
         px,
         round,
      },
      tokens::{
         BETWEEN,
         Font,
         GREEN,
         SPACE,
      },
   },
   Scene,
   pieces::{
      icon,
      rest,
      words,
   },
   search::{
      Field,
      field,
      typing_in,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const HEIGHT: f32 = 32.0;
const FIELD_WIDTH: f32 = 230.0;
/// The songs have to be this wide, or there is only an icon for the order.
const NAME_FITS: f32 = 480.0;
const FIELD: Field = Field {
   hint:   "Search in this playlist",
   glyph:  Glyph::Search,
   height: HEIGHT,
   focus:  FILTER,
   clear:  CLEAR_FILTER,
};

/// `None` for albums and everything else that has an order of its own.
pub(super) fn tools(scene: &Scene<'_>) -> Option<Ui> {
   let shelf = scene.shelf;
   if !shelf.can_sort() {
      return None;
   }
   let typing = typing_in(scene, library::Field::Songs, &shelf.order.words);
   let has_name = scene.room.songs >= NAME_FITS;
   let around = ElementStyle {
      width: px(FIELD_WIDTH),
      flex_shrink: Some(1.0),
      ..ElementStyle::default()
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(BETWEEN),
      height: px(HEIGHT),
      width: FULL,
      margin: edges(0.0, 0.0, 8.0, 0.0),
      padding: edges(0.0, SPACE, 0.0, SPACE),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   Some(boxed(panel(look, vec![
      boxed(panel(around, vec![field(&typing, &FIELD)])),
      rest(Some(sort_button(shelf.order.by, shelf.order.is_reversed, has_name)), JustifyVal::End),
   ])))
}

fn sort_button(by: SortBy, is_reversed: bool, has_name: bool) -> Ui {
   let color = if by == SortBy::Playlist { UiColor::Muted } else { GREEN };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(BETWEEN),
      height: px(HEIGHT),
      padding: edges(0.0, 10.0, 0.0, 10.0),
      corner_radii: round(HEIGHT / 2.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let direction = arrow(by, is_reversed).map(|glyph| icon(glyph, 14.0, color));
   let sign = direction.unwrap_or_else(|| icon(Glyph::Sort, 16.0, color));
   let name = has_name.then(|| words(say(name(by)), Font::BUTTON, 220.0, color));
   boxed(Panel {
      press: Some(UiAction::new(SORT, 0)),
      tells_place: true,
      ..panel(look, name.into_iter().chain([sign]).collect())
   })
}

pub(super) const fn name(by: SortBy) -> &'static str {
   match by {
      SortBy::Playlist => "Playlist order",
      SortBy::Title => "Title",
      SortBy::Artist => "Artist",
      SortBy::Added => "Recently added",
      SortBy::Album => "Album",
      SortBy::Length => "Length",
   }
}

/// Up means that it starts with A or with the oldest one.
pub(super) fn arrow(by: SortBy, is_reversed: bool) -> Option<Glyph> {
   let starts_with_newest = by == SortBy::Added;
   match by {
      SortBy::Playlist => None,
      _ if is_reversed == starts_with_newest => Some(Glyph::ArrowUp),
      _ => Some(Glyph::ArrowDown),
   }
}
