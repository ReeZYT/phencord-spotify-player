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
         library::{
            self,
            Page,
         },
         parts::{
            Glyph,
            Panel,
         },
      },
      BACK,
      CLEAR,
      CLOSE,
      FOCUS,
      FORWARD,
      FULL as FULLSCREEN,
      HOME,
      PROFILE,
      buttons::{
         button,
         button_in,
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
         BETWEEN,
         Font,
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

pub(super) const WIDTH: f32 = 460.0;
const HEIGHT: f32 = 42.0;
const AVATAR: f32 = 32.0;

/// What a text field looks like, and the keys of its actions.
pub(crate) struct Field {
   pub(crate) hint:   &'static str,
   pub(crate) glyph:  Glyph,
   pub(crate) height: f32,
   pub(crate) focus:  u32,
   pub(crate) clear:  u32,
}

const SEARCH: Field = Field {
   hint:   "Search songs, artists, albums and playlists",
   glyph:  Glyph::Search,
   height: HEIGHT,
   focus:  FOCUS,
   clear:  CLEAR,
};

/// The state of the text field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Typing {
   pub(crate) text:         String,
   pub(crate) has_focus:    bool,
   pub(crate) all_selected: bool,
}

/// `text` is what is in the field while another one is used.
pub(super) fn typing_in(scene: &Scene<'_>, field: library::Field, text: &str) -> Typing {
   if scene.shelf.field() == field {
      return scene.typing.clone();
   }
   Typing {
      text: text.to_owned(),
      ..Typing::default()
   }
}

pub(super) fn top_row(scene: &Scene<'_>) -> Ui {
   let typing = typing_in(scene, library::Field::Search, &scene.shelf.query);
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
   let full = if scene.is_full { "Leave fullscreen" } else { "Fullscreen" };
   let full = button(FULLSCREEN, 0, Glyph::Full, full, scene.is_full, 32.0);
   let right = boxed(panel(right, vec![full, avatar(scene), cross("Close", CLOSE, 0, 32.0)]));
   let left = ElementStyle {
      align_items: Some(AlignVal::Center),
      flex_grow: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   let left = boxed(panel(left, vec![
      arrow(scene, false),
      arrow(scene, true),
      rest(Some(home(scene)), JustifyVal::End),
   ]));
   boxed(panel(look, vec![
      left,
      boxed(panel(middle, vec![field(&typing, &SEARCH)])),
      rest(Some(right), JustifyVal::End),
   ]))
}

/// Goes to the page that was there before, or back again.
fn arrow(scene: &Scene<'_>, is_forward: bool) -> Ui {
   let (key, glyph, tooltip) = if is_forward { (FORWARD, Glyph::Forward, "Forward") } else { (BACK, Glyph::Back, "Back") };
   let color = if scene.shelf.can_travel(is_forward) { UiColor::Strong } else { UiColor::Muted };
   let look = ElementStyle {
      opacity: (color == UiColor::Muted).then_some(0.5),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![button_in(color, UiAction::new(key, 0), glyph, tooltip, 32.0)]))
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

pub(crate) fn cross(tooltip: &str, key: u32, arg: u64, size: f32) -> Ui {
   Ui::IconButton {
      icon: "XSmall",
      fallback: "✕",
      tooltip: say(tooltip).to_owned(),
      size,
      color: None,
      action: UiAction::new(key, arg),
   }
}

pub(crate) fn field(typing: &Typing, field: &Field) -> Ui {
   let height = field.height;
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
   let mut parts = vec![
      icon(field.glyph, 18.0, UiColor::Muted),
      typed(typing, field.hint, Font::FIELD),
      rest(None, JustifyVal::End),
   ];
   // Long texts don't go behind it.
   parts.extend((!typing.text.is_empty()).then(|| cross("Clear", field.clear, 0, 26.0)));
   let border = if typing.has_focus { (UiColor::Strong, 0.9) } else { (UiColor::Muted, HAIRLINE) };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::FIELD)),
      line: Some(border),
      press: Some(UiAction::new(field.focus, 0)),
      ..panel(look, parts)
   })
}

/// The text and the caret behind it.
pub(crate) fn typed(typing: &Typing, hint: &str, font: Font) -> Ui {
   let is_selected = typing.has_focus && typing.all_selected && !typing.text.is_empty();
   let (text, color) = if typing.text.is_empty() {
      (say(hint), UiColor::Muted)
   } else {
      (typing.text.as_str(), UiColor::Strong)
   };
   let whole = ElementStyle {
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let text = Panel {
      ground: is_selected.then_some((GREEN, 0.35)),
      ..panel(whole, vec![line(text.to_owned(), font.size, font.height, font.weight, color)])
   };
   let mut parts = vec![boxed(text)];
   if typing.has_focus && !is_selected {
      // In front of the hint, and behind everything else.
      parts.insert(usize::from(!typing.text.is_empty()), caret(font.size + 4.0));
   }
   let look = ElementStyle {
      // If it's too long only the end can be seen, that's where somebody types.
      justify_content: (!typing.text.is_empty()).then_some(JustifyVal::End),
      align_items: Some(AlignVal::Center),
      min_width: ZERO,
      overflow_x: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   boxed(panel(look, parts))
}

/// It keeps its place while it can't be seen, or the text would move.
fn caret(height: f32) -> Ui {
   let look = ElementStyle {
      width: Some(LengthVal::DevicePx(1.0)),
      height: px(height),
      margin: edges(0.0, 1.0, 0.0, 1.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: caret::is_visible().then_some((UiColor::Strong, 1.0)),
      ..panel(look, Vec::new())
   })
}
