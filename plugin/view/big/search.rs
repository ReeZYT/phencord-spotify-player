//! The row at the top: the search field with the button for the home page next to
//! it. Your profile and the button that closes everything are on the right.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
   LengthVal,
   OverflowVal,
};

use super::{
   super::{
      super::{
         caret,
         language::say,
         library::Page,
         parts::{
            Glyph,
            Panel,
         },
      },
      CLEAR,
      CLOSE,
      FOCUS,
      HOME,
      PROFILE,
      buttons::button,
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
         BETWEEN,
         GREEN,
         HAIRLINE,
         ground,
      },
   },
   Scene,
   pieces::{
      centered,
      icon,
      line_around,
      picture,
      rest,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const HINT: &str = "Search songs, artists, albums and playlists";
pub(super) const WIDTH: f32 = 460.0;
const HEIGHT: f32 = 42.0;
const AVATAR: f32 = 32.0;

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
   let right = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(BETWEEN),
      ..ElementStyle::default()
   };
   let right = boxed(panel(right, vec![avatar(scene), cross("Close", CLOSE, 0, 32.0)]));
   boxed(panel(look, vec![
      rest(Some(home(scene)), JustifyVal::End),
      boxed(panel(middle, vec![field(typing, HINT, HEIGHT)])),
      rest(Some(right), JustifyVal::End),
   ]))
}

fn home(scene: &Scene<'_>) -> Ui {
   let is_there = scene.shelf.page() == Page::Home;
   let mut button = centered(HEIGHT, button(HOME, 0, Glyph::Home, "Home", false, 32.0));
   button.look.corner_radii = round(HEIGHT / 2.0);
   button.look.margin = edges(0.0, BETWEEN, 0.0, 0.0);
   button.ground = Some((UiColor::Muted, if is_there { ground::CHOSEN_HOVER } else { ground::FIELD }));
   boxed(button)
}

/// Your picture, opens your profile.
fn avatar(scene: &Scene<'_>) -> Ui {
   let shelf = scene.shelf;
   let url = shelf.profile.as_ref().and_then(|profile| profile.picture.as_ref());
   let picture = match shelf.cover(url) {
      Some(path) => picture(Some(path), AVATAR, AVATAR / 2.0),
      None => icon(Glyph::Person, 18.0, UiColor::Strong),
   };
   let mut button = centered(AVATAR, picture);
   button.look.corner_radii = round(AVATAR / 2.0);
   button.ground = Some((UiColor::Muted, ground::CHOSEN));
   button.press = Some(UiAction::new(PROFILE, 0));
   boxed(button)
}

pub(super) fn cross(tooltip: &str, key: u32, arg: u64, size: f32) -> Ui {
   Ui::IconButton {
      icon: "XSmall",
      fallback: "✕",
      tooltip: say(tooltip).to_owned(),
      size,
      color: None,
      action: UiAction::new(key, arg),
   }
}

pub(super) fn field(typing: &Typing, hint: &str, height: f32) -> Ui {
   let is_selected = typing.has_focus && typing.all_selected && !typing.text.is_empty();
   let (text, color) = if typing.text.is_empty() {
      (say(hint), UiColor::Muted)
   } else {
      (typing.text.as_str(), UiColor::Strong)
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
      ..panel(ElementStyle::default(), vec![line(text.to_owned(), 14.0, 20.0, 400.0, color)])
   };
   let mut parts = vec![boxed(text)];
   if typing.has_focus && !is_selected {
      // In front of the hint, and behind everything else.
      parts.insert(usize::from(!typing.text.is_empty()), caret());
   }
   let text = ElementStyle {
      align_items: Some(AlignVal::Center),
      min_width: ZERO,
      ..ElementStyle::default()
   };
   let clear = (!typing.text.is_empty()).then(|| cross("Clear", CLEAR, 0, 26.0));
   let border = if typing.has_focus { (UiColor::Strong, 0.9) } else { (UiColor::Muted, HAIRLINE) };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::FIELD)),
      line: Some(border),
      press: Some(UiAction::new(FOCUS, 0)),
      ..panel(look, vec![
         icon(Glyph::Search, 18.0, UiColor::Muted),
         boxed(panel(text, parts)),
         rest(clear, JustifyVal::End),
      ])
   })
}

/// It keeps its place while it can't be seen, or the text would move.
fn caret() -> Ui {
   let look = ElementStyle {
      width: Some(LengthVal::DevicePx(1.0)),
      height: px(18.0),
      margin: edges(0.0, 1.0, 0.0, 1.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: caret::is_visible().then_some((UiColor::Strong, 1.0)),
      ..panel(look, Vec::new())
   })
}
