//! The text fields in the middle.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
   JustifyVal,
   LengthVal,
   OverflowVal,
};

use super::{
   super::{
      activity::{
         Input,
         Kind,
         is_app_id,
      },
      desk::{
         Desk,
         Source,
      },
      games,
      medal,
      moments::Change,
      texts::say,
      typing,
   },
   CLEAR,
   FIELD,
   KIND,
   MEDAL,
   TIMER,
   change,
   picture,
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
         GAP,
         GREEN,
         HAIRLINE,
         RED,
         Row,
         SPACE,
         WHITE,
         ZERO,
         any_scroller,
         boxed,
         column,
         cross,
         edges,
         ground,
         icon,
         line_around,
         pane,
         panel,
         px,
         radius,
         rest,
         round,
         typed,
         words,
      },
      parts::{
         Glyph,
         Panel,
      },
      scroll,
   },
};

const PICTURE: f32 = 56.0;
pub(super) const ROW: f32 = 64.0;
const INPUT: f32 = 36.0;
const TICK: f32 = 22.0;
const LOGO: f32 = 32.0;

pub(super) fn fields(desk: &Desk, width: f32) -> Ui {
   let look = ElementStyle {
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   let inside = width - 2.0 * SPACE;
   let half = (inside - GAP) / 2.0;
   let two = |left: (Input, &'static str, &'static str), right: (Input, &'static str, &'static str)| {
      Row::new(ROW, move |_| {
         let field = |(which, label, hint): (Input, &'static str, &'static str)| labeled(label, input(desk, which, hint, half), half);
         side_by_side(vec![field(left), field(right)])
      })
   };
   let mut rows = vec![Row::new(ROW, move |is_hovered| medal(desk, is_hovered, inside))];
   rows.extend(change::rows(desk, inside));
   rows.extend([
      two((Input::Title, "Name of the preset", "Only you see this"), (Input::Name, "Name of the game", "Minecraft")),
   ]);
   if matches!(desk.draft.change(), Change::Steps { .. }) {
      // More texts need more room.
      rows.extend([(Input::Details, "First line", "In the menu | In a match"), (Input::State, "Second line", "Alone | With friends")].map(|(which, label, hint)| {
         Row::new(ROW, move |_| side_by_side(vec![labeled(label, input(desk, which, hint, inside), inside)]))
      }));
   } else {
      rows.push(two((Input::Details, "First line", "Empty"), (Input::State, "Second line", "Empty")));
   }
   rows.extend([
      Row::new(ROW, move |_| side_by_side(vec![labeled("What you do", kinds(desk), inside)])),
      Row::new(ROW, move |_| side_by_side(vec![labeled("Timer", timer(desk), inside)])),
      two((Input::Large, "Large picture", "https://"), (Input::LargeText, "Text on hover", "Empty")),
      two((Input::Small, "Small picture", "https://"), (Input::SmallText, "Text on hover", "Empty")),
      two((Input::FirstButton, "First button", "Empty"), (Input::FirstUrl, "Link of the button", "https://")),
      two((Input::SecondButton, "Second button", "Empty"), (Input::SecondUrl, "Link of the button", "https://")),
   ]);
   pane(look, vec![head(desk, inside), any_scroller(scroll::RPC_FIELDS, 0.0, "phencord-rpc-fields", &rows)])
}

fn head(desk: &Desk, width: f32) -> Ui {
   let width = width - PICTURE - SPACE;
   let kind = match desk.opened {
      Source::Game(_) => "Locked, edit a copy to change it",
      Source::Own(_) => "Your preset",
      Source::New => "New preset",
   };
   let title = Some(desk.draft.shown_title()).filter(|title| !title.is_empty()).unwrap_or_else(|| say("Without a name"));
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(SPACE),
      padding: edges(SPACE, SPACE, 6.0, SPACE),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      picture(&desk.draft.large, desk.typing != Some(Input::Large), PICTURE, radius::PANE),
      column(vec![
         words(say(kind), Font::SMALL, width, UiColor::Muted),
         words(title, Font::LARGE, width, UiColor::Strong),
      ]),
   ]))
}

pub(super) fn side_by_side(parts: Vec<Ui>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::End),
      column_gap: px(GAP),
      // The list has some space at its sides already.
      padding: edges(0.0, 4.0, 0.0, 4.0),
      width: FULL,
      height: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, parts))
}

/// A text field or buttons with their name above them.
pub(super) fn labeled(label: &'static str, child: Ui, width: f32) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      row_gap: px(4.0),
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![words(say(label), Font::TINY, width, UiColor::Muted), child]))
}

pub(super) fn input(desk: &Desk, input: Input, hint: &'static str, width: f32) -> Ui {
   let is_locked = desk.is_locked(input);
   let mut state = typing::state(desk, input);
   if is_locked {
      // What it's right now.
      desk.shown().0.activity.text(input).clone_into(&mut state.text);
   }
   let is_wrong = match input {
      // If it's empty, there can still be the one of CustomRPC.
      Input::AppId => !is_app_id(if state.text.trim().is_empty() { &desk.app_id } else { state.text.trim() }),
      _ => desk.draft.problems().iter().any(|(wrong, _)| *wrong == input),
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      width: FULL,
      height: Some(LengthVal::DevicePx(INPUT)),
      padding: edges(0.0, 4.0, 0.0, 10.0),
      corner_radii: round(radius::ROW),
      border_widths: line_around(),
      overflow_x: Some(OverflowVal::Hidden),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let line = match (is_wrong, state.has_focus) {
      (true, _) => (RED, 0.9),
      (false, true) => (UiColor::Strong, 0.9),
      (false, false) => (UiColor::Muted, HAIRLINE),
   };
   let has_clear = state.has_focus && !state.text.is_empty();
   // Links are long. While somebody types the end is shown, and the beginning otherwise.
   let text = if state.has_focus || state.text.is_empty() {
      typed(&state, say(hint), Font::FIELD)
   } else {
      words(&state.text, Font::FIELD, width - 18.0, if is_locked { UiColor::Muted } else { UiColor::Strong })
   };
   let mut parts = vec![text, rest(None, JustifyVal::End)];
   parts.extend(has_clear.then(|| cross(say("Clear"), CLEAR, input.index() as u64, 24.0)));
   boxed(Panel {
      ground: (!is_locked).then_some((UiColor::Muted, ground::FIELD)),
      line: Some(line),
      press: (!is_locked).then(|| UiAction::new(FIELD, input.index() as u64)),
      ..panel(look, parts)
   })
}

/// The tick that makes any game look like it's recorded with Medal.
fn medal(desk: &Desk, is_hovered: bool, width: f32) -> Ui {
   let is_on = medal::is_on(&desk.draft);
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(SPACE),
      padding: edges(0.0, SPACE, 0.0, SPACE),
      margin: edges(4.0, 4.0, 4.0, 4.0),
      corner_radii: round(radius::PANE),
      flex_grow: Some(1.0),
      ..ElementStyle::default()
   };
   let tick = if is_on {
      icon(Glyph::CheckCircle, TICK, GREEN)
   } else {
      let look = ElementStyle {
         width: px(TICK),
         height: px(TICK),
         corner_radii: round(TICK / 2.0),
         border_widths: edges(2.0, 2.0, 2.0, 2.0),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      boxed(Panel {
         line: Some((UiColor::Muted, 0.9)),
         ..panel(look, Vec::new())
      })
   };
   let width = width - TICK - LOGO - 4.0 * SPACE - 8.0;
   let about = if is_on { "With the logo, texts and buttons of Medal" } else { "Looks like you record clips of this game" };
   boxed(Panel {
      press: Some(UiAction::new(MEDAL, u64::from(!is_on))),
      ground: Some((UiColor::Muted, if is_hovered { ground::CHOSEN } else { ground::FIELD })),
      ..panel(look, vec![
         tick,
         picture(games::MEDAL, true, LOGO, radius::ROW),
         column(vec![
            words(say("With Medal"), Font::BUTTON, width, UiColor::Strong),
            words(say(about), Font::TINY, width, UiColor::Muted),
         ]),
      ])
   })
}

fn kinds(desk: &Desk) -> Ui {
   let chips = Kind::ALL.into_iter().zip(0..);
   row_of(chips.map(|(kind, index)| option(desk, kind.name(), desk.draft.kind == kind, UiAction::new(KIND, index))).collect())
}

fn timer(desk: &Desk) -> Ui {
   row_of(vec![
      option(desk, "Counts from when you activate it", desk.draft.has_timer, UiAction::new(TIMER, 1)),
      option(desk, "No timer", !desk.draft.has_timer, UiAction::new(TIMER, 0)),
   ])
}

pub(super) fn row_of(chips: Vec<Ui>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(BETWEEN),
      height: px(INPUT),
      ..ElementStyle::default()
   };
   boxed(panel(look, chips))
}

/// Nobody can choose something else for a game.
fn option(desk: &Desk, text: &'static str, is_chosen: bool, press: UiAction) -> Ui {
   chip_with(say(text), is_chosen, Some(press).filter(|_| !desk.is_game()))
}

/// Something to choose, the chosen one is white.
pub(super) fn chip(text: &str, is_chosen: bool, press: UiAction) -> Ui {
   chip_with(text, is_chosen, Some(press))
}

fn chip_with(text: &str, is_chosen: bool, press: Option<UiAction>) -> Ui {
   let (ground, color) = if is_chosen { ((WHITE, 1.0), DARK) } else { ((UiColor::Muted, ground::FIELD), UiColor::Strong) };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      height: px(30.0),
      padding: edges(0.0, 12.0, 0.0, 12.0),
      corner_radii: round(15.0),
      opacity: press.is_none().then_some(0.5),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      press,
      ground: Some(ground),
      ..panel(look, vec![words(text, Font::SMALL, 260.0, color)])
   })
}
