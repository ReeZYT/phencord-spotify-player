//! What others see right now, and the buttons for that.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
};

use super::{
   super::{
      desk::{
         Desk,
         Source,
      },
      texts::{
         say,
         say_with,
      },
   },
   ACTIVATE,
   DELETE,
   RESET,
   SAVE,
   STOP,
   gray_button,
   green_button,
   plan,
   text_button,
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
         FULL,
         Font,
         GREEN,
         RED,
         SPACE,
         boxed,
         centered,
         column,
         edges,
         ground,
         icon,
         pane,
         panel,
         px,
         rest,
         words,
      },
      parts::Glyph,
   },
};

/// The most that the buttons need.
const BUTTONS: f32 = 660.0;

pub(super) fn bar(desk: &Desk, width: f32) -> Ui {
   let width = (width - BUTTONS - 60.0).max(120.0);
   let (color, title, about) = match &desk.live {
      Some(live) => (GREEN, say_with("Live: {}", live.activity.name.trim()), "Others see this right now"),
      None => (UiColor::Muted, say("Nothing is live").to_owned(), "Others don't see anything of this"),
   };
   let mut parts = vec![
      boxed(centered(12.0, icon(Glyph::Circle, 10.0, color))),
      column(vec![
         words(&title, Font::BUTTON, width, UiColor::Strong),
         words(say(about), Font::SMALL, width, UiColor::Muted),
      ]),
   ];
   parts.push(rest(Some(buttons(desk)), JustifyVal::End));
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(SPACE),
      padding: edges(12.0, 12.0, 12.0, SPACE),
      width: FULL,
      ..ElementStyle::default()
   };
   let around = ElementStyle {
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   let mut rows = vec![boxed(panel(look, parts))];
   if let Some(progress) = desk.live.as_ref().and_then(|live| plan::of_live(live, width + BUTTONS)) {
      let look = ElementStyle {
         padding: edges(0.0, 12.0, 12.0, SPACE),
         width: FULL,
         ..ElementStyle::default()
      };
      rows.push(boxed(panel(look, vec![progress])));
   }
   pane(around, rows)
}

fn buttons(desk: &Desk) -> Ui {
   let action = |key| Some(UiAction::new(key, 0));
   let is_changed = desk.is_changed();
   let is_own = matches!(desk.opened, Source::Own(_));
   let mut buttons = Vec::new();
   if is_own {
      let text = if desk.is_deleting { "Really delete?" } else { "Delete" };
      buttons.push(text_button(say(text), (RED, 0.15), RED, action(DELETE)));
   }
   if is_changed && desk.opened != Source::New {
      buttons.push(gray_button(say("Undo"), action(RESET)));
   }
   if !is_own {
      let text = if desk.is_game() { "Edit a copy" } else { "Save as own preset" };
      buttons.push(gray_button(say(text), action(SAVE)));
   } else if is_changed {
      buttons.push(gray_button(say("Save"), action(SAVE)));
   }
   if desk.live.is_some() {
      buttons.push(gray_button(say("Turn off"), action(STOP)));
   }
   let is_same = desk.live.as_ref().is_some_and(|live| live.source == desk.opened);
   if desk.is_draft_live() {
      buttons.push(text_button(say("Is live"), (GREEN, ground::CHOSEN), GREEN, None));
   } else {
      let text = if is_same { "Apply" } else { "Activate" };
      buttons.push(green_button(say(text), action(ACTIVATE).filter(|_| desk.draft.problems().is_empty())));
   }
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(BETWEEN),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, buttons))
}
