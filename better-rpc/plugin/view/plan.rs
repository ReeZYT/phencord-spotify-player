//! What somebody can choose for a game with matches, and how far they are.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
};

use super::{
   super::{
      desk::{
         Desk,
         Live,
      },
      texts::{
         say,
         say_with,
      },
   },
   AFTER,
   AGAIN,
   LAST_MATCH,
   MATCHES,
   PEOPLE,
   change::one,
   fields::{
      ROW,
      chip,
      row_of,
   },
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
         Row,
         boxed,
         panel,
         rest,
         words,
      },
      text::time,
   },
};

/// These have their own button, the others come after them.
const MATCHES_SHOWN: u32 = 5;

pub(super) fn rows(desk: &Desk, width: f32) -> Vec<Row<'_>> {
   let Some(team) = desk.draft.players() else {
      return Vec::new();
   };
   let plan = desk.draft.shown_plan();
   if desk.draft.team().is_none() {
      let people = desk.draft.party.map_or(0, |[people, _]| people);
      return vec![Row::new(ROW, move |_| people_of(team.most, "Not shown", people, width))];
   }
   let mut rows = vec![
      Row::new(ROW, move |_| {
         let more = plan.matches.max(MATCHES_SHOWN) + 1;
         let mut chips = vec![chip(say("No end"), plan.matches == 0, UiAction::new(MATCHES, 0))];
         chips.extend((1..=MATCHES_SHOWN).map(|matches| number(MATCHES, matches, plan.matches)));
         chips.extend((plan.matches > MATCHES_SHOWN).then(|| number(MATCHES, plan.matches, plan.matches)));
         chips.push(chip("+", false, UiAction::new(MATCHES, u64::from(more))));
         one("How many matches", row_of(chips), width)
      }),
      Row::new(ROW, move |_| {
         people_of(team.most, if team.is_shown { "Random" } else { "Not shown" }, plan.people, width)
      }),
   ];
   if plan.matches > 0 {
      rows.push(Row::new(ROW, move |_| {
         let chips = [("Stay in the lobby", false), ("Turn off", true)].map(|(text, is_off)| {
            chip(say(text), plan.is_off == is_off, UiAction::new(AFTER, u64::from(is_off)))
         });
         one("After the last match", row_of(chips.into()), width)
      }));
   }
   rows
}

fn number(key: u32, number: u32, chosen: u32) -> Ui {
   chip(&number.to_string(), number == chosen, UiAction::new(key, u64::from(number)))
}

/// `any` is the name of the first one, that's 0.
fn people_of(most: u32, any: &'static str, chosen: u32, width: f32) -> Ui {
   let mut chips = vec![chip(say(any), chosen == 0, UiAction::new(PEOPLE, 0))];
   chips.extend((1..=most).map(|people| number(PEOPLE, people, chosen)));
   one("How many people are in your lobby", row_of(chips), width)
}

/// Which match it is, and how long it takes until all of them are over.
fn progress(number: u32, matches: u32, left: Option<u64>) -> String {
   let number = number.to_string();
   let Some(left) = left else {
      return say_with("Match {}", &number);
   };
   say_with("Match {} of {}, over in {}", &number).replacen("{}", &matches.to_string(), 1).replacen("{}", &time(left * 1000), 1)
}

fn line(text: &str, width: f32, button: Option<Ui>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   let text = words(text, Font::SMALL, width, UiColor::Muted);
   boxed(panel(look, vec![text, rest(button, JustifyVal::End)]))
}

/// For the preview. `None` without an end.
pub(super) fn of_preview(desk: &Desk, width: f32) -> Option<Ui> {
   let plan = desk.plan();
   let moment = desk.shown().0;
   if moment.is_over {
      let again = chip(say("Once more"), false, UiAction::new(AGAIN, 0));
      return Some(line(say("All matches are over"), width - 120.0, Some(again)));
   }
   let left = desk.left()?;
   Some(line(&progress(moment.number, plan.matches, Some(left)), width, None))
}

/// For what others see, with the button that ends it after this match. `None` if there is none.
pub(super) fn of_live(live: &Live, width: f32) -> Option<Ui> {
   let (moment, plan) = (live.moment(), live.plan());
   if moment.number == 0 || moment.is_over {
      return None;
   }
   let is_last = plan.is_off && plan.matches == moment.number;
   let text = if is_last { "Turns off after this match" } else { "Turn off after this match" };
   let button = chip(say(text), is_last, UiAction::new(LAST_MATCH, 0));
   Some(line(&progress(moment.number, plan.matches, live.left()), width - 300.0, Some(button)))
}
