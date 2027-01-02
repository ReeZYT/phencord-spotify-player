//! How it will look for others, without them seeing it.

use std::time::Duration;

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   FlexDir,
   JustifyVal,
   PositionVal,
};

use super::{
   super::{
      activity::{
         Activity,
         Input,
      },
      desk::Desk,
      pictures::{
         self,
         Picture,
      },
      texts::{
         say,
         say_with,
      },
   },
   SKIP,
   fields::chip,
   picture,
   plan,
};
use crate::plugins::{
   api::{
      Ui,
      UiAction,
      UiColor,
   },
   spotify_player::{
      kit::{
         FULL,
         Font,
         GAP,
         GREEN,
         RED,
         SPACE,
         ZERO,
         boxed,
         centered,
         column,
         edges,
         ground,
         icon,
         pane,
         panel,
         paragraph,
         px,
         rest,
         radius,
         round,
         words,
      },
      parts::{
         Glyph,
         Panel,
      },
      text,
   },
};

const PICTURE: f32 = 80.0;
const SMALL_PICTURE: f32 = 28.0;
const AVATAR: f32 = 32.0;
/// A link isn't loaded while somebody is still typing it.
const PAUSE: Duration = Duration::from_millis(700);

pub(super) fn preview(desk: &Desk, width: f32) -> Ui {
   let look = ElementStyle {
      width: px(width),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let inside = width - 2.0 * SPACE;
   let (moment, seconds) = desk.shown();
   let (about, color) = if desk.is_draft_live() {
      ("This is what others see right now", GREEN)
   } else {
      ("Only you see this", UiColor::Muted)
   };
   let parts = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      row_gap: px(GAP),
      padding: edges(SPACE, SPACE, SPACE, SPACE),
      width: FULL,
      ..ElementStyle::default()
   };
   let title = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let mut rows = vec![
      boxed(panel(title, vec![
         words(say("Live preview"), Font::HEADING, inside, UiColor::Strong),
         words(say(about), Font::SMALL, inside, color),
      ])),
   ];
   if moment.is_over && desk.plan().is_off {
      rows.push(paragraph(say("Others don't see anything after the last match"), Font::SMALL, inside, UiColor::Strong));
   } else {
      rows.extend([
         card(desk, &moment.activity, seconds, inside),
         words(say("In the list of members"), Font::TINY, inside, UiColor::Muted),
         member(desk, inside),
      ]);
   }
   if let Some(until) = moment.until {
      rows.insert(2, next(until.saturating_sub(desk.reached()), inside));
   }
   if let Some(progress) = plan::of_preview(desk, inside) {
      rows.insert(1, progress);
   }
   rows.extend(notes(desk).into_iter().map(|(text, color)| paragraph(text, Font::SMALL, inside, color)));
   pane(look, vec![boxed(panel(parts, rows))])
}

fn can_load(desk: &Desk, input: Input) -> bool {
   desk.typing != Some(input) || desk.typed_at.is_none_or(|typed_at| typed_at.elapsed() > PAUSE)
}

/// Looks like the activity in Discord's profile.
fn card(desk: &Desk, draft: &Activity, seconds: u64, width: f32) -> Ui {
   let inside = width - 2.0 * GAP;
   let has_picture = !(draft.large.trim().is_empty() && draft.small.trim().is_empty());
   let text = if has_picture { inside - PICTURE - GAP } else { inside };
   let line = |text_: &str, font, color| words(text_.trim(), font, text, color);
   let name = Some(draft.name.trim()).filter(|name| !name.is_empty()).unwrap_or_else(|| say("Name of the game"));
   let mut lines = vec![line(name, Font::BUTTON, UiColor::Strong)];
   let texts = [&draft.details, &draft.state].into_iter().filter(|text| !text.trim().is_empty());
   lines.extend(texts.map(|text| line(text, Font::SMALL, UiColor::Normal)));
   if let Some(line) = numbers(draft, seconds, text) {
      lines.push(line);
   }
   let mut parts = vec![column(lines)];
   if has_picture {
      parts.insert(0, pictures(desk, draft));
   }
   let row = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(GAP),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   let mut rows = vec![
      words(say(draft.kind.name()), Font::TINY, inside, UiColor::Strong),
      boxed(panel(row, parts)),
   ];
   let buttons = draft.buttons.iter().filter(|button| !button.text.trim().is_empty());
   rows.extend(buttons.map(|button| button_of(button.text.trim(), inside)));
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      row_gap: px(8.0),
      padding: edges(GAP, GAP, GAP, GAP),
      corner_radii: round(radius::PANE),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::FIELD)),
      ..panel(look, rows)
   })
}

/// When something else comes, and a button that goes there right away.
fn next(seconds: u64, width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   let button = chip(say("Show it"), false, UiAction::new(SKIP, 0));
   boxed(panel(look, vec![
      words(&say_with("Changes in {}", &text::time(seconds * 1000)), Font::SMALL, width - 110.0, UiColor::Muted),
      rest(Some(button), JustifyVal::End),
   ]))
}

/// The timer, and how many play together.
fn numbers(draft: &Activity, seconds: u64, width: f32) -> Option<Ui> {
   let party = draft.shown_party();
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(4.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let mut parts = Vec::new();
   if draft.has_timer {
      parts.extend([icon(Glyph::Gamepad, 14.0, GREEN), words(&text::time(seconds * 1000), Font::SMALL, width - 18.0, GREEN)]);
   }
   if let Some([size, most]) = party {
      let text = say_with("{} of {}", &size.to_string()).replacen("{}", &most.to_string(), 1);
      parts.extend([icon(Glyph::Friends, 14.0, UiColor::Muted), words(&text, Font::SMALL, width / 2.0, UiColor::Muted)]);
   }
   (!parts.is_empty()).then(|| boxed(panel(look, parts)))
}

/// The small one is in the corner of the large one.
fn pictures(desk: &Desk, draft: &Activity) -> Ui {
   let (large, small) = (draft.large.trim(), draft.small.trim());
   if large.is_empty() {
      return picture(small, can_load(desk, Input::Small), PICTURE, radius::PANE);
   }
   let look = ElementStyle {
      position: Some(PositionVal::Relative),
      width: px(PICTURE),
      height: px(PICTURE),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let mut parts = vec![picture(large, can_load(desk, Input::Large), PICTURE, radius::PANE)];
   if !small.is_empty() {
      let corner = ElementStyle {
         position: Some(PositionVal::Absolute),
         inset: EdgeLengths {
            right:  px(-4.0),
            bottom: px(-4.0),
            ..EdgeLengths::default()
         },
         ..ElementStyle::default()
      };
      parts.push(boxed(panel(corner, vec![picture(small, can_load(desk, Input::Small), SMALL_PICTURE, SMALL_PICTURE / 2.0)])));
   }
   boxed(panel(look, parts))
}

fn button_of(text: &str, width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(JustifyVal::Center),
      height: px(32.0),
      corner_radii: round(radius::PANE),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::CHOSEN)),
      ..panel(look, vec![words(text, Font::BUTTON, width - SPACE, UiColor::Strong)])
   })
}

fn member(desk: &Desk, width: f32) -> Ui {
   let mut avatar = centered(AVATAR, icon(Glyph::Person, 16.0, UiColor::Strong));
   avatar.look.corner_radii = round(AVATAR / 2.0);
   avatar.ground = Some((UiColor::Muted, ground::EMPTY));
   let width = width - AVATAR - 3.0 * GAP;
   let about = say_with(desk.draft.kind.sentence(), desk.draft.name.trim());
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(GAP),
      padding: edges(8.0, GAP, 8.0, GAP),
      corner_radii: round(radius::PANE),
      flex_shrink: Some(0.0),
      min_height: ZERO,
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::FIELD)),
      ..panel(look, vec![
         boxed(avatar),
         column(vec![
            words(say("You"), Font::BUTTON, width, UiColor::Strong),
            words(&about, Font::TINY, width, UiColor::Muted),
         ]),
      ])
   })
}

/// What is wrong, and what somebody should know.
fn notes(desk: &Desk) -> Vec<(&'static str, UiColor)> {
   let mut notes = Vec::new();
   if desk.app_of(&desk.draft).is_none() {
      notes.push((say("The application ID is missing. Enter it at the top"), RED));
   } else if desk.draft.app().is_none() && !desk.draft.name.trim().is_empty() {
      notes.push((say("Discord doesn't know this game. Voice channels show the name of your application instead"), UiColor::Muted));
   }
   notes.extend(desk.draft.problems().first().map(|(_, problem)| (say(problem), RED)));
   let has_failed = |url: &str| pictures::get(url, false) == Some(Picture::Failed);
   if has_failed(&desk.draft.large) || has_failed(&desk.draft.small) {
      notes.push((say("A picture can't be loaded, check its link"), RED));
   }
   if desk.has_old {
      notes.push((say("Phencord's own CustomRPC is still on. Turn it off, or others could see that one instead"), UiColor::Muted));
   }
   notes
}
