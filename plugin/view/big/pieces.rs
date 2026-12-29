//! What several parts of the big player are made of.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   FlexDir,
   JustifyVal,
   LengthVal,
};

use super::super::{
   super::{
      library::{
         Kind,
         List,
         Shelf,
      },
      parts::{
         Glyph,
         Panel,
         Part,
      },
      text,
   },
   style::{
      FULL,
      ZERO,
      boxed,
      edges,
      line,
      panel,
      px,
      round,
   },
   tokens::{
      DARK,
      Font,
      GAP,
      GREEN,
      PURPLE,
      WHITE,
      ground,
      radius,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

/// Width of the buttons in a row.
pub(super) const SMALL_BUTTON: f32 = 28.0;

pub(super) const fn line_around() -> EdgeLengths {
   const LINE: Option<LengthVal> = Some(LengthVal::DevicePx(1.0));
   EdgeLengths {
      top:    LINE,
      right:  LINE,
      bottom: LINE,
      left:   LINE,
   }
}

pub(super) fn icon(glyph: Glyph, size: f32, color: UiColor) -> Ui {
   Part::Icon { glyph, size, color }.into()
}

/// One line of text that ends with an ellipsis if it's wider than `width`.
pub(super) fn words(text: &str, font: Font, width: f32, color: UiColor) -> Ui {
   let text = text::fit(text, font.size, width);
   line(text, font.size, font.height, font.weight, color)
}

pub(super) fn muted(text: &str, width: f32) -> Ui {
   words(text, Font::SMALL, width, UiColor::Muted)
}

pub(super) fn heading(text: &str, width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::End),
      padding: edges(0.0, 8.0, 6.0, 8.0),
      flex_shrink: Some(0.0),
      height: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![words(text, Font::HEADING, width - 16.0, UiColor::Strong)]))
}

/// Something in the middle of a box with this width and height.
pub(super) fn centered(side: f32, child: Ui) -> Panel {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(JustifyVal::Center),
      width: px(side),
      height: px(side),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   panel(look, vec![child])
}

/// A round button that is filled with one color, like the one for play.
pub(super) fn round_button(glyph: Glyph, side: f32, ground: UiColor, press: UiAction) -> Ui {
   let mut button = centered(side, icon(glyph, side * 0.45, DARK));
   button.look.corner_radii = round(side / 2.0);
   button.ground = Some((ground, 1.0));
   button.press = Some(press);
   boxed(button)
}

/// A button that is only an icon. Something can open next to it.
pub(super) fn small_button(glyph: Glyph, color: UiColor, press: UiAction) -> Ui {
   boxed(Panel {
      press: Some(press),
      tells_place: true,
      ..centered(SMALL_BUTTON, icon(glyph, 18.0, color))
   })
}

/// Opens the picker. It has a check mark if the song is in a playlist already.
pub(super) fn add_button(is_saved: bool, press: UiAction) -> Ui {
   if is_saved {
      small_button(Glyph::CheckCircle, GREEN, press)
   } else {
      small_button(Glyph::PlusCircle, UiColor::Muted, press)
   }
}

/// Square with a cover, or an empty one until it's loaded.
pub(super) fn cover(path: Option<&String>, side: f32) -> Ui {
   picture(path, side, radius::COVER)
}

pub(super) fn picture(path: Option<&String>, side: f32, radius: f32) -> Ui {
   let picture = path.map(|path| {
      Part::File {
         id: "phencord-player-list-cover",
         path: path.clone(),
         size: side,
         radius,
      }
      .into()
   });
   let look = ElementStyle {
      width: px(side),
      height: px(side),
      flex_shrink: Some(0.0),
      corner_radii: round(radius),
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::EMPTY)),
      ..panel(look, picture.into_iter().collect())
   })
}

/// The liked songs have no cover, in Spotify it's a heart. Artists are round.
pub(super) fn list_cover(shelf: &Shelf, list: &List, side: f32) -> Ui {
   if list.kind == Kind::Liked {
      let mut heart = centered(side, icon(Glyph::Heart, side * 0.45, WHITE));
      heart.look.corner_radii = round(radius::COVER);
      heart.ground = Some((PURPLE, 1.0));
      return boxed(heart);
   }
   let radius = if list.kind == Kind::Artist { side / 2.0 } else { radius::COVER };
   picture(shelf.cover(list.cover_url.as_ref()), side, radius)
}

/// Things below each other that take the space that is left.
pub(super) fn column(lines: Vec<Ui>) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      justify_content: Some(JustifyVal::Center),
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   boxed(panel(look, lines))
}

/// Takes the space that is left, `side` says where the child is.
pub(super) fn rest(child: Option<Ui>, side: JustifyVal) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(side),
      flex_grow: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   boxed(panel(look, child.into_iter().collect()))
}

/// How strong the background of a row is.
pub(super) fn ground_of(is_chosen: bool, is_hovered: bool) -> Option<(UiColor, f32)> {
   let strength = match (is_chosen, is_hovered) {
      (true, true) => ground::CHOSEN_HOVER,
      (true, false) => ground::CHOSEN,
      (false, true) => ground::HOVER,
      (false, false) => return None,
   };
   Some((UiColor::Muted, strength))
}

/// Something in a list, without a click.
pub(super) fn plain_row(ground: Option<(UiColor, f32)>, parts: Vec<Ui>) -> Panel {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(GAP),
      padding: edges(0.0, 8.0, 0.0, 8.0),
      corner_radii: round(radius::ROW),
      flex_shrink: Some(0.0),
      width: FULL,
      height: FULL,
      ..ElementStyle::default()
   };
   Panel {
      ground,
      ..panel(look, parts)
   }
}

/// Something in a list that you can click.
pub(super) fn row(action: UiAction, ground: Option<(UiColor, f32)>, parts: Vec<Ui>) -> Ui {
   boxed(Panel {
      press: Some(action),
      ..plain_row(ground, parts)
   })
}

/// The same for a song, a right click opens its menu.
pub(super) fn song_row(
   action: UiAction,
   menu: UiAction,
   ground: Option<(UiColor, f32)>,
   parts: Vec<Ui>,
) -> Ui {
   boxed(Panel {
      press: Some(action),
      right_press: Some(menu),
      tells_place: true,
      ..plain_row(ground, parts)
   })
}
