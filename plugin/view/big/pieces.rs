//! What several parts of the big player are made of.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   FlexDir,
   JustifyVal,
   LengthVal,
   PositionVal,
};

use super::{
   Scene,
   super::{
      super::{
         cover,
         language::say,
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
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

/// Width of the buttons in a row.
pub(crate) const SMALL_BUTTON: f32 = 28.0;

pub(crate) const fn line_around() -> EdgeLengths {
   const LINE: Option<LengthVal> = Some(LengthVal::DevicePx(1.0));
   EdgeLengths {
      top:    LINE,
      right:  LINE,
      bottom: LINE,
      left:   LINE,
   }
}

pub(crate) fn icon(glyph: Glyph, size: f32, color: UiColor) -> Ui {
   Part::Icon { glyph, size, color }.into()
}

/// One line of text that ends with an ellipsis if it's wider than `width`.
pub(crate) fn words(text: &str, font: Font, width: f32, color: UiColor) -> Ui {
   let text = text::fit(text, font.size, width);
   line(text, font.size, font.height, font.weight, color)
}

/// A name that leads somewhere.
pub(super) fn link(text: &str, font: Font, width: f32, color: UiColor, press: UiAction) -> Ui {
   let look = ElementStyle {
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let link = boxed(Panel {
      press: Some(press),
      is_link: true,
      ..panel(look, vec![words(text, font, width, color)])
   });
   // Only the name can be clicked, not the space next to it.
   boxed(panel(ElementStyle::default(), vec![link]))
}

/// The same for every artist of a song, `press` gets which one it is.
pub(super) fn artists(names: &str, font: Font, width: f32, color: UiColor, press: impl Fn(u64) -> UiAction) -> Ui {
   let space = text::width(" ", font.size);
   let mut left = width;
   let mut parts = Vec::new();
   let mut names = names.split(", ").zip(0..).peekable();
   while let Some((name, index)) = names.next() {
      let text = if names.peek().is_some() { format!("{name},") } else { name.to_owned() };
      parts.push(link(&text, font, left, color, press(index)));
      left -= text::width(&text, font.size) + space;
      // The next one would only be a few letters.
      if left < 3.0 * font.size {
         break;
      }
   }
   let look = ElementStyle {
      column_gap: px(0.25 * font.size),
      height: px(font.height),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, parts))
}

pub(super) fn muted(text: &str, width: f32) -> Ui {
   words(text, Font::SMALL, width, UiColor::Muted)
}

/// Translates the text.
pub(super) fn heading(text: &str, width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::End),
      padding: edges(0.0, 8.0, 6.0, 8.0),
      flex_shrink: Some(0.0),
      height: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![words(say(text), Font::HEADING, width - 16.0, UiColor::Strong)]))
}

/// Something in the middle of a box with this width and height.
pub(crate) fn centered(side: f32, child: Ui) -> Panel {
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
pub(crate) fn round_button(glyph: Glyph, side: f32, ground: UiColor, press: UiAction) -> Ui {
   let mut button = centered(side, icon(glyph, side * 0.45, DARK));
   button.look.corner_radii = round(side / 2.0);
   button.ground = Some((ground, 1.0));
   button.press = Some(press);
   boxed(button)
}

/// A button that is only an icon. Something can open next to it.
pub(crate) fn small_button(glyph: Glyph, color: UiColor, press: UiAction) -> Ui {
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

/// Covers that are larger than this need a sharper picture.
const SMALL_COVER: f32 = 56.0;

/// The liked songs have no cover, in Spotify it's a heart. Artists are round.
pub(super) fn list_cover(shelf: &Shelf, list: &List, side: f32) -> Ui {
   if list.kind == Kind::Liked {
      let mut heart = centered(side, icon(Glyph::Heart, side * 0.45, WHITE));
      heart.look.corner_radii = round(radius::COVER);
      heart.ground = Some((PURPLE, 1.0));
      return boxed(heart);
   }
   let radius = if list.kind == Kind::Artist { side / 2.0 } else { radius::COVER };
   sized_picture(shelf, list.cover_url.as_ref(), side, radius)
}

/// A cover with a button on it that plays or pauses, for while the mouse is there.
pub(super) fn cover_with_button(cover: Ui, side: f32, radius: f32, is_playing: bool, press: UiAction) -> Ui {
   let glyph = if is_playing { Glyph::Pause } else { Glyph::Play };
   let mut button = centered(side, icon(glyph, side * 0.5, WHITE));
   button.look.position = Some(PositionVal::Absolute);
   button.look.inset = EdgeLengths {
      top: ZERO,
      left: ZERO,
      ..EdgeLengths::default()
   };
   button.look.corner_radii = round(radius);
   button.ground = Some((DARK, 0.55));
   button.press = Some(press);
   let look = ElementStyle {
      position: Some(PositionVal::Relative),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![cover, boxed(button)]))
}

/// The same for a list.
pub(super) fn playable_cover(scene: &Scene<'_>, list: &List, side: f32, press: UiAction) -> Ui {
   let radius = if list.kind == Kind::Artist { side / 2.0 } else { radius::COVER };
   cover_with_button(list_cover(scene.shelf, list, side), side, radius, scene.is_playing(list), press)
}

/// Takes the file that is large enough for this.
pub(super) fn sized_picture(shelf: &Shelf, url: Option<&String>, side: f32, radius: f32) -> Ui {
   let path = shelf.cover(url);
   let path = path.map(|path| if side > SMALL_COVER { cover::card(path) } else { path.clone() });
   picture(path.as_ref(), side, radius)
}

/// Things below each other that take the space that is left.
pub(crate) fn column(lines: Vec<Ui>) -> Ui {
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
pub(crate) fn rest(child: Option<Ui>, side: JustifyVal) -> Ui {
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
pub(crate) fn ground_of(is_chosen: bool, is_hovered: bool) -> Option<(UiColor, f32)> {
   let strength = match (is_chosen, is_hovered) {
      (true, true) => ground::CHOSEN_HOVER,
      (true, false) => ground::CHOSEN,
      (false, true) => ground::HOVER,
      (false, false) => return None,
   };
   Some((UiColor::Muted, strength))
}

/// Something in a list, without a click.
pub(crate) fn plain_row(ground: Option<(UiColor, f32)>, parts: Vec<Ui>) -> Panel {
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
