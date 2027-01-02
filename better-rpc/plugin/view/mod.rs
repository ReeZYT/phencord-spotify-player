//! The window, it looks like the soundboard and the big Spotify player.
//!
//! ```text
//! name                       application, place of the button, close
//! your presets    | picture, title    | preview like in Discord
//! games           | text fields       | preview in the list of members
//!                 | ...               | what is wrong with it
//! what is live    | delete, undo, save, turn off, activate
//! ```

mod actions;
mod bar;
mod change;
mod fields;
mod plan;
mod presets;
mod preview;

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
   JustifyVal,
   LengthVal,
   OverflowVal,
   PositionVal,
};

use super::{
   activity::{
      Input,
      is_app_id,
   },
   desk::{
      self,
      Desk,
      desk,
   },
   pictures::{
      self,
      Picture,
   },
   texts::say,
};
use crate::plugins::{
   api::{
      Ui,
      UiAction,
      UiColor,
   },
   spotify_player::{
      kit::{
         BETWEEN,
         DARK,
         FULL,
         Font,
         GREEN,
         ZERO,
         boxed,
         centered,
         cross,
         edges,
         ground,
         icon,
         line_around,
         over_everything,
         panel,
         px,
         radius,
         rest,
         round,
         toast,
         words,
      },
      parts::{
         Glyph,
         GlyphButton,
         Layer,
         Panel,
         Part,
      },
      scroll,
   },
};

pub(super) use actions::*;

const WIDTH: f32 = 1080.0;
const HEIGHT: f32 = 740.0;
/// Share of Discord's window that it may use.
const SHARE: f32 = 0.94;
/// The field for the application.
const ID: f32 = 190.0;
/// The sides get smaller if the window is narrower than this.
const NARROW: f32 = 1000.0;

/// How wide the parts are.
#[derive(Clone, Copy, Debug)]
struct Widths {
   presets: f32,
   fields:  f32,
   preview: f32,
   window:  f32,
}

impl Widths {
   fn new() -> Self {
      let window = scroll::window().map_or(WIDTH, |[screen, _]| (screen * SHARE).min(WIDTH));
      let (presets, preview) = if window < NARROW { (220.0, 284.0) } else { (272.0, 340.0) };
      Self {
         presets,
         preview,
         // One pixel for the line on both sides.
         fields: window - presets - preview - 4.0 * BETWEEN - 2.0,
         window: window - 2.0 * BETWEEN - 2.0,
      }
   }
}

/// The button in Discord that opens the window. It's green while others see something.
pub(super) fn open_button() -> Ui {
   let color = if desk().live.is_some() { GREEN } else { UiColor::Muted };
   Part::GlyphButton(GlyphButton {
      glyph: Glyph::Gamepad,
      // Any icon that Discord has, it's only there for the click.
      icon: "VoiceNormal",
      fallback: "🎮",
      tooltip: "Better CustomRPC".to_owned(),
      size: 32.0,
      color,
      action: UiAction::new(OPEN, 0),
   })
   .into()
}

/// `None` if it's closed.
pub(crate) fn window() -> Option<Ui> {
   let desk = desk::desk();
   if !desk.is_open {
      return None;
   }
   let widths = Widths::new();
   let middle = ElementStyle {
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      column_gap: px(BETWEEN),
      min_height: ZERO,
      width: FULL,
      ..ElementStyle::default()
   };
   let mut rows = vec![
      top_row(&desk, widths.window),
      boxed(panel(middle, vec![
         presets::presets(&desk, widths.presets),
         fields::fields(&desk, widths.fields),
         preview::preview(&desk, widths.preview),
      ])),
      bar::bar(&desk, widths.window),
   ];
   rows.extend(desk.notice().map(|text| toast(say(text))));
   let look = ElementStyle {
      position: Some(PositionVal::Relative),
      flex_direction: Some(FlexDir::Column),
      row_gap: px(BETWEEN),
      padding: edges(BETWEEN, BETWEEN, BETWEEN, BETWEEN),
      width: px(WIDTH),
      height: px(HEIGHT),
      max_width: Some(LengthVal::Fraction(SHARE)),
      max_height: Some(LengthVal::Fraction(0.92)),
      corner_radii: round(radius::WINDOW),
      border_widths: line_around(),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   let window = Panel {
      layer: Some(Layer::Window),
      ..panel(look, rows)
   };
   let shade = Panel {
      layer: Some(Layer::Shade),
      press: Some(UiAction::new(CLOSE, 0)),
      ..panel(over_everything(), Vec::new())
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(JustifyVal::Center),
      ..over_everything()
   };
   Some(boxed(panel(look, vec![boxed(shade), boxed(window)])))
}

/// The name, and the settings that are the same for all presets.
fn top_row(desk: &Desk, width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(10.0),
      padding: edges(0.0, 0.0, 0.0, 10.0),
      flex_shrink: Some(0.0),
      width: FULL,
      height: px(36.0),
      ..ElementStyle::default()
   };
   let id_width = if width > NARROW { ID } else { ID - 30.0 };
   let field = ElementStyle {
      width: px(id_width),
      flex_shrink: Some(0.0),
      margin: edges(0.0, 10.0, 0.0, 0.0),
      ..ElementStyle::default()
   };
   let hint = if is_app_id(&desk.app_id) { "The one of CustomRPC" } else { "123456789012345678" };
   let mut settings = vec![
      words(say("Application ID"), Font::SMALL, 120.0, UiColor::Muted),
      boxed(panel(field, vec![fields::input(desk, Input::AppId, hint, id_width)])),
   ];
   if width > NARROW {
      settings.push(words(say("Button"), Font::SMALL, 80.0, UiColor::Muted));
   }
   settings.extend([("Next to your name", false), ("Above the chat", true)].map(|(text, is_above)| {
      fields::chip(say(text), desk.above_chat == is_above, UiAction::new(ABOVE_CHAT, u64::from(is_above)))
   }));
   settings.push(cross(say("Close"), CLOSE, 0, 32.0));
   let right = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(BETWEEN),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      icon(Glyph::Gamepad, 20.0, UiColor::Strong),
      words("Better CustomRPC", Font::HEADING, 300.0, UiColor::Strong),
      rest(Some(boxed(panel(right, settings))), JustifyVal::End),
   ]))
}

/// The picture behind a link, or an icon as long as it isn't there. `radius` is for both.
fn picture(url: &str, can_load: bool, side: f32, radius: f32) -> Ui {
   if let Some(Picture::Ready { large, small }) = pictures::get(url, can_load) {
      return Part::File {
         id: "phencord-rpc-picture",
         path: if side > 48.0 { large } else { small },
         size: side,
         radius,
      }
      .into();
   }
   let mut empty = centered(side, icon(Glyph::Picture, side * 0.45, UiColor::Muted));
   empty.look.corner_radii = round(radius);
   empty.ground = Some((UiColor::Muted, ground::EMPTY));
   boxed(empty)
}

/// A button with a text. Without an action it can't be clicked right now.
fn text_button(text: &str, ground: (UiColor, f32), color: UiColor, press: Option<UiAction>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(JustifyVal::Center),
      height: px(36.0),
      padding: edges(0.0, 16.0, 0.0, 16.0),
      corner_radii: round(radius::PANE),
      opacity: press.is_none().then_some(0.5),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      press,
      ground: Some(ground),
      ..panel(look, vec![words(text, Font::BUTTON, 260.0, color)])
   })
}

/// The most important button.
fn green_button(text: &str, press: Option<UiAction>) -> Ui {
   text_button(text, (GREEN, 1.0), DARK, press)
}

fn gray_button(text: &str, press: Option<UiAction>) -> Ui {
   text_button(text, (UiColor::Muted, ground::CHOSEN), UiColor::Strong, press)
}
