//! The window that asks which playlists a song should be in, the same as in
//! Spotify.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   FlexDir,
   JustifyVal,
   LengthVal,
   OverflowVal,
   PositionVal,
};

use super::{
   super::{
      super::{
         language::{
            say,
            say_with,
         },
         library::{
            Corner,
            List,
            Picker,
         },
         parts::{
            Glyph,
            Layer,
            Panel,
         },
         scroll,
      },
      CANCEL,
      CHECK,
      CLEAR,
      CREATE,
      FOCUS,
      SAVE,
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
         GREEN,
         WHITE,
      },
   },
   Scene,
   head,
   over_everything,
   pieces::{
      column,
      ground_of,
      icon,
      line_around,
      list_cover,
      row,
      words,
   },
   scroller::{
      Row,
      scroller,
   },
   search,
   states::empty,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const WIDTH: f32 = 300.0;
const COVER: f32 = 40.0;
const ROW: f32 = COVER + 14.0;
const HEADING: f32 = 34.0;
const NAME: f32 = 184.0;
/// For the text if there is no playlist.
const NOTHING: f32 = 130.0;
/// Everything except the playlists.
const REST: f32 = 188.0;
const HIGHEST: f32 = 480.0;

const FIELD: search::Field = search::Field {
   hint:   "Find a playlist",
   glyph:  Glyph::Search,
   height: 32.0,
   focus:  FOCUS,
   clear:  CLEAR,
};

/// The picker, and something behind it that takes the clicks next to it.
pub(super) fn picker(scene: &Scene<'_>, picker: &Picker) -> [Ui; 2] {
   at_corner(picker.corner, CANCEL, window(scene, picker))
}

/// Puts `child` at this corner. A click anywhere else sends `close`.
pub(crate) fn at_corner(corner: Option<Corner>, close: u32, child: Ui) -> [Ui; 2] {
   let behind = Panel {
      layer: Some(Layer::Clear),
      press: Some(UiAction::new(close, 0)),
      ..panel(over_everything(), Vec::new())
   };
   // Its lower corner is where the one of `child` is, so that can have any
   // size.
   let place = match corner {
      Some(corner) => {
         ElementStyle {
            position: Some(PositionVal::Absolute),
            inset: EdgeLengths {
               top:    ZERO,
               left:   corner.left.map_or(ZERO, |left| Some(LengthVal::DevicePx(left))),
               right:  None,
               bottom: None,
            },
            width: corner.left.is_none().then_some(LengthVal::DevicePx(corner.right)),
            height: Some(LengthVal::DevicePx(corner.bottom)),
            align_items: Some(AlignVal::End),
            justify_content: Some(JustifyVal::End),
            ..ElementStyle::default()
         }
      },
      None => {
         ElementStyle {
            align_items: Some(AlignVal::Center),
            justify_content: Some(JustifyVal::Center),
            ..over_everything()
         }
      },
   };
   [boxed(behind), boxed(panel(place, vec![child]))]
}

fn window(scene: &Scene<'_>, picker: &Picker) -> Ui {
   let choices = scene.shelf.choices(picker);
   let mut rows = Vec::new();
   for (title, lists) in ["Saved in", "Your playlists"].into_iter().zip(&choices) {
      if lists.is_empty() {
         continue;
      }
      rows.push((HEADING, Row::new(HEADING, move |_| small_heading(title))));
      rows.extend(lists.iter().map(|&(index, list)| {
         let row = Row::new(ROW, move |is_hovered| choice(scene, picker, list, index, is_hovered));
         (ROW, row)
      }));
   }
   let height = rows.iter().map(|(height, _)| height).sum::<f32>().max(NOTHING);
   let rows: Vec<_> = rows.into_iter().map(|(_, row)| row).collect();
   let lists = if rows.is_empty() {
      empty(Glyph::Search, "No playlist found", "You can make a new one", WIDTH)
   } else {
      scroller(scene, scroll::PICKER, WIDTH, "phencord-player-picker", &rows)
   };

   let divider = ElementStyle {
      height: Some(LengthVal::DevicePx(1.0)),
      margin: edges(6.0, 12.0, 0.0, 12.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let divider = Panel {
      ground: Some((UiColor::Muted, 0.25)),
      ..panel(divider, Vec::new())
   };
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      width: px(WIDTH),
      height: px((height + REST).min(HIGHEST)),
      max_height: FULL,
      flex_shrink: Some(0.0),
      corner_radii: round(8.0),
      border_widths: line_around(),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   boxed(Panel {
      layer: Some(Layer::Window),
      ..panel(look, vec![
         small_heading("Add to playlist"),
         around(32.0, search::field(scene.typing, &FIELD)),
         around(40.0, new_list(picker)),
         boxed(divider),
         lists,
         footer((!picker.toggled.is_empty()).then_some(("Done", SAVE, WHITE))),
      ])
   })
}

pub(crate) fn small_heading(text: &str) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::End),
      height: px(HEADING),
      padding: edges(0.0, 12.0, 6.0, 8.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![line(say(text).to_owned(), 13.0, 17.0, 700.0, UiColor::Muted)]))
}

/// The same space on both sides as the playlists have.
pub(super) fn around(height: f32, child: Ui) -> Ui {
   let look = ElementStyle {
      height: px(height),
      margin: edges(2.0, 8.0, 2.0, 8.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![child]))
}

fn new_list(picker: &Picker) -> Ui {
   let text = match picker.query.trim() {
      "" => say("New playlist").to_owned(),
      name => say_with("New playlist \"{}\"", name),
   };
   row(UiAction::new(CREATE, 0), None, vec![
      icon(Glyph::Plus, 16.0, UiColor::Strong),
      words(&text, Font::TITLE, NAME + 40.0, UiColor::Strong),
   ])
}

fn choice(scene: &Scene<'_>, picker: &Picker, list: &List, index: u64, is_hovered: bool) -> Ui {
   let shelf = scene.shelf;
   let is_checked = shelf.is_checked(picker, list);
   let about = match is_checked {
      None => say("Loading").to_owned(),
      Some(_) => list.count.map(head::songs).unwrap_or_default(),
   };
   let mark = is_checked.map(|is_checked| {
      if is_checked {
         icon(Glyph::CheckCircle, 18.0, GREEN)
      } else {
         icon(Glyph::Circle, 18.0, UiColor::Muted)
      }
   });
   let mut parts = vec![
      list_cover(shelf, list, COVER),
      column(vec![
         words(list.title(), Font::TITLE, NAME, UiColor::Strong),
         words(&about, Font::TINY, NAME, UiColor::Muted),
      ]),
   ];
   parts.extend(mark);
   row(UiAction::new(CHECK, index), ground_of(false, is_hovered), parts)
}

/// Cancel, and a button with this text, key and color.
pub(super) fn footer(done: Option<(&str, u32, UiColor)>) -> Ui {
   let button = |text: &str, key, ground: Option<UiColor>| {
      let look = ElementStyle {
         align_items: Some(AlignVal::Center),
         height: px(32.0),
         padding: edges(0.0, 14.0, 0.0, 14.0),
         corner_radii: round(16.0),
         ..ElementStyle::default()
      };
      let color = if ground.is_some() { DARK } else { UiColor::Muted };
      boxed(Panel {
         press: Some(UiAction::new(key, 0)),
         ground: ground.map(|ground| (ground, 1.0)),
         ..panel(look, vec![line(say(text).to_owned(), 14.0, 18.0, 700.0, color)])
      })
   };
   let mut buttons = vec![button("Cancel", CANCEL, None)];
   buttons.extend(done.map(|(text, key, color)| button(text, key, Some(color))));
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(JustifyVal::End),
      column_gap: px(4.0),
      height: px(52.0),
      padding: edges(0.0, 10.0, 0.0, 10.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, buttons))
}
