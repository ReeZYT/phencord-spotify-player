//! The search field and the button that closes the big player.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
   LengthVal,
   OverflowVal,
};

use super::{
   super::{
      super::parts::{
         Glyph,
         Panel,
      },
      CLEAR,
      CLOSE,
      FOCUS,
      style::{
         FULL,
         boxed,
         edges,
         line,
         panel,
         px,
         round,
      },
      tokens::{
         GREEN,
         HAIRLINE,
         ground,
      },
   },
   Scene,
   pieces::{
      icon,
      line_around,
      rest,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const HINT: &str = "Search songs, artists, albums and playlists";
const WIDTH: f32 = 460.0;

/// The state of the text field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in super::super::super) struct Typing {
   pub(in super::super::super) text:         String,
   pub(in super::super::super) has_focus:    bool,
   pub(in super::super::super) all_selected: bool,
}

pub(super) fn top_row(scene: &Scene<'_>) -> Ui {
   // The picker has the only text field while it's open.
   let below_picker = Typing {
      text: scene.shelf.query.clone(),
      ..Typing::default()
   };
   let typing = if scene.shelf.picker.is_some() { &below_picker } else { scene.typing };
   let middle = ElementStyle {
      width: px(WIDTH),
      flex_shrink: Some(1.0),
      ..ElementStyle::default()
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      rest(None, JustifyVal::Start),
      boxed(panel(middle, vec![field(typing, HINT, 42.0)])),
      rest(Some(cross("Close", CLOSE, 0, 32.0)), JustifyVal::End),
   ]))
}

pub(super) fn cross(tooltip: &str, key: u32, arg: u64, size: f32) -> Ui {
   Ui::IconButton {
      icon: "XSmall",
      fallback: "✕",
      tooltip: tooltip.to_owned(),
      size,
      color: None,
      action: UiAction::new(key, arg),
   }
}

pub(super) fn field(typing: &Typing, hint: &str, height: f32) -> Ui {
   let cursor = if typing.has_focus { "|" } else { "" };
   let is_selected = typing.has_focus && typing.all_selected && !typing.text.is_empty();
   let (text, color) = if typing.text.is_empty() {
      (format!("{cursor}{hint}"), UiColor::Muted)
   } else if is_selected {
      (typing.text.clone(), UiColor::Strong)
   } else {
      (format!("{}{cursor}", typing.text), UiColor::Strong)
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      flex_grow: Some(1.0),
      width: FULL,
      height: Some(LengthVal::DevicePx(height)),
      column_gap: px(8.0),
      padding: edges(0.0, 6.0, 0.0, 12.0),
      corner_radii: round(height / 2.0),
      border_widths: line_around(),
      overflow_x: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   let text = Panel {
      ground: is_selected.then_some((GREEN, 0.35)),
      ..panel(ElementStyle::default(), vec![line(text, 14.0, 20.0, 400.0, color)])
   };
   let clear = (!typing.text.is_empty()).then(|| cross("Clear", CLEAR, 0, 26.0));
   let border = if typing.has_focus { (UiColor::Strong, 0.9) } else { (UiColor::Muted, HAIRLINE) };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::FIELD)),
      line: Some(border),
      press: Some(UiAction::new(FOCUS, 0)),
      ..panel(look, vec![
         icon(Glyph::Search, 18.0, UiColor::Muted),
         boxed(text),
         rest(clear, JustifyVal::End),
      ])
   })
}
