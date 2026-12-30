//! The menu of a song. What doesn't work right now says why. The menu of a playlist
//! looks the same, that is in `dialog`.

use phencord_themes::{
   ElementStyle,
   FlexDir,
};

use super::{
   super::{
      super::{
         language::say,
         library::{
            Choice,
            Menu,
         },
         parts::{
            Glyph,
            Layer,
            Panel,
         },
      },
      CHOOSE,
      CLOSE_MENU,
      style::{
         boxed,
         edges,
         panel,
         px,
         round,
      },
      tokens::{
         Font,
         GREEN,
         radius,
      },
   },
   Scene,
   picker::at_corner,
   pieces::{
      column,
      icon,
      line_around,
      plain_row,
      words,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

pub(in super::super::super) const WIDTH: f32 = 248.0;
const SPACE: f32 = 6.0;
const ROW: f32 = 38.0;
const TEXT: f32 = 192.0;

pub(super) fn menu(scene: &Scene<'_>, menu: &Menu) -> [Ui; 2] {
   let choices = Choice::ALL.into_iter().zip(0..);
   let choices = choices.filter(|(choice, _)| scene.shelf.has_choice(menu, *choice));
   let rows = choices.map(|(choice, index)| boxed(row(scene, menu, choice, index)));
   at_corner(menu.corner, CLOSE_MENU, window(rows.collect()))
}

/// How high it is with so many rows.
pub(in super::super::super) const fn height(rows: usize) -> f32 {
   rows as f32 * ROW + 2.0 * SPACE + 2.0
}

pub(super) fn window(rows: Vec<Ui>) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      width: px(WIDTH),
      padding: edges(SPACE, SPACE, SPACE, SPACE),
      corner_radii: round(radius::PANE),
      border_widths: line_around(),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      layer: Some(Layer::Window),
      ..panel(look, rows)
   })
}

/// One of the choices, `parts` are behind its text.
pub(super) fn choice(icon: Ui, text: &str, color: UiColor, press: UiAction, parts: Vec<Ui>) -> Ui {
   let mut row = plain_row(None, vec![icon, column(vec![words(say(text), Font::BUTTON, TEXT, color)])]);
   row.children.extend(parts);
   row.look.height = px(ROW);
   row.press = Some(press);
   boxed(row)
}

fn row(scene: &Scene<'_>, menu: &Menu, choice: Choice, index: u64) -> Panel {
   let is_liked = scene.shelf.is_liked(&menu.track.uri) == Some(true);
   let (glyph, text) = match choice {
      Choice::Pick => (Glyph::Plus, "Add to playlist"),
      Choice::Like if is_liked => (Glyph::Heart, "Remove from Liked Songs"),
      Choice::Like => (Glyph::HeartLine, "Save to Liked Songs"),
      Choice::Remove => (Glyph::Minus, "Remove from this playlist"),
      Choice::Top => (Glyph::ToTop, "Move to the top"),
      Choice::End => (Glyph::ToEnd, "Move to the end"),
      Choice::Queue => (Glyph::Queue, "Add to queue"),
      Choice::Radio => (Glyph::Radio, "Go to song radio"),
      Choice::Artist => (Glyph::Person, "Go to artist"),
      Choice::Album => (Glyph::Disc, "Go to album"),
      Choice::Copy => (Glyph::Link, "Copy song link"),
   };
   let why_not = scene.shelf.why_not(menu, choice);
   let color = if why_not.is_some() { UiColor::Muted } else { UiColor::Strong };
   let icon_color = if choice == Choice::Like && is_liked { GREEN } else { UiColor::Muted };
   let mut lines = vec![words(say(text), Font::BUTTON, TEXT, color)];
   lines.extend(why_not.map(|why| words(say(why), Font { size: 11.0, height: 14.0, ..Font::TINY }, TEXT, UiColor::Muted)));
   let mut row = plain_row(None, vec![icon(glyph, 16.0, icon_color), column(lines)]);
   row.look.height = px(ROW);
   row.press = why_not.is_none().then(|| UiAction::new(CHOOSE, index));
   row
}
