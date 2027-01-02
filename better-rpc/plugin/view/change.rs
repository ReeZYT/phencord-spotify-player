//! Whether both lines change by themselves, and what that means for this game.

use super::{
   super::{
      desk::Desk,
      matches::Basis,
      medal,
      moments::{
         Change,
         Pace,
      },
      texts::say,
   },
   CHANGE,
   MODE,
   fields::{
      ROW,
      chip,
      labeled,
      row_of,
      side_by_side,
   },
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
         BETWEEN,
         Font,
         GREEN,
         Row,
         paragraph,
      },
      text,
   },
};

/// Two lines of text.
const HINT: f32 = 46.0;
/// Chips without a name above them.
const MORE: f32 = 42.0;

pub(super) fn rows(desk: &Desk, width: f32) -> Vec<Row<'_>> {
   let mut rows = modes(desk, width);
   // There is only one way for a game where you choose the mode.
   if rows.is_empty() || !desk.is_game() {
      rows.push(Row::new(ROW, move |_| one("Changes by itself", ways(desk), width)));
   }
   rows.extend(plan::rows(desk, width));
   if let Change::Steps { is_random, pace } = desk.draft.change() {
      rows.push(Row::new(ROW, move |_| one("In which order", orders(is_random, pace), width)));
      rows.push(Row::new(ROW, move |_| one("How long one text stays", paces(is_random, pace), width)));
   }
   let (text, color) = hint(desk);
   rows.push(Row::new(HINT, move |_| side_by_side(vec![paragraph(say(text), Font::SMALL, width - 8.0, color)])));
   rows
}

pub(super) fn one(label: &'static str, chips: Ui, width: f32) -> Ui {
   side_by_side(vec![labeled(label, chips, width)])
}

/// What somebody can play in a game like Roblox, as many next to each other as fit.
fn modes(desk: &Desk, width: f32) -> Vec<Row<'_>> {
   let modes = desk.draft.modes();
   if modes.is_empty() {
      return Vec::new();
   }
   let all = std::iter::once(say("Only the game")).chain(modes.iter().copied()).zip(0..);
   let (mut lines, mut used) = (vec![Vec::new()], 0.0);
   for (mode, number) in all {
      let needs = text::width(mode, 13.0) + 24.0 + BETWEEN;
      if used + needs > width {
         lines.push(Vec::new());
         used = 0.0;
      }
      used += needs;
      lines.last_mut().into_iter().for_each(|line: &mut Vec<_>| line.push((mode, number)));
   }
   let now = desk.draft.details.trim();
   let is_open = !medal::is_on(&desk.draft) && desk.draft.change() == Change::Never;
   let chips = move |line: &[(&'static str, u64)]| {
      row_of(line.iter().map(|(mode, number)| {
         let is_chosen = is_open && if *number == 0 { now.is_empty() } else { now == *mode };
         chip(mode, is_chosen, UiAction::new(MODE, *number))
      }).collect())
   };
   lines.into_iter().enumerate().map(|(index, line)| {
      let height = if index == 0 { ROW } else { MORE };
      Row::new(height, move |_| if index == 0 { one("What you play in it", chips(&line), width) } else { side_by_side(vec![chips(&line)]) })
   }).collect()
}

fn change_to(text: &'static str, change: Change, is_chosen: bool) -> Ui {
   chip(say(text), is_chosen, UiAction::new(CHANGE, change.number()))
}

fn ways(desk: &Desk) -> Ui {
   let now = desk.draft.change();
   let mut chips = vec![change_to("Stays the same", Change::Never, now == Change::Never)];
   if let Some((title, _)) = desk.draft.play() {
      chips.push(change_to("Automatic", Change::LikeGame(title), matches!(now, Change::LikeGame(_))));
   }
   let steps = if matches!(now, Change::Steps { .. }) { now } else { Change::Steps { is_random: false, pace: Pace::default() } };
   if !desk.is_game() {
      chips.push(change_to("Your own texts", steps, steps == now));
   }
   row_of(chips)
}

fn orders(is_random: bool, pace: Pace) -> Ui {
   row_of([("One after the other", false), ("Random", true)].map(|(text, wanted)| {
      change_to(text, Change::Steps { is_random: wanted, pace }, is_random == wanted)
   }).into())
}

fn paces(is_random: bool, pace: Pace) -> Ui {
   row_of(Pace::ALL.map(|wanted| change_to(wanted.name(), Change::Steps { is_random, pace: wanted }, pace == wanted)).into())
}

/// What somebody should know about it.
fn hint(desk: &Desk) -> (&'static str, UiColor) {
   let basis = desk.draft.play().map(|(_, play)| play.basis);
   match (desk.draft.change(), basis) {
      (Change::Never, _) if !desk.draft.modes().is_empty() && !medal::is_on(&desk.draft) => {
         ("Others see a new choice right away, the timer goes on. You can also write something else into the first line", GREEN)
      },
      (Change::LikeGame(_), Some(Basis::Known)) if desk.is_game() => ("Changes by itself like the real game, match after match", GREEN),
      (Change::LikeGame(_), Some(Basis::Similar)) if desk.is_game() => ("Changes by itself, match after match. The real game can use other words", GREEN),
      (Change::LikeGame(_), _) if desk.is_game() => ("Made up: the real game only shows its name and the timer", GREEN),
      (Change::Steps { .. }, _) => ("Write more texts into a line with | between them. {1-20} becomes a random number", UiColor::Muted),
      (Change::LikeGame(_), Some(Basis::Known)) => ("Changes by itself like the real game, match after match. That's why the gray fields are locked", GREEN),
      (Change::LikeGame(_), Some(Basis::Similar)) => ("Changes by itself, match after match. The real game can use other words. The gray fields are locked", GREEN),
      (Change::LikeGame(_), _) => ("Made up: the real game only shows its name and the timer. The gray fields are locked", GREEN),
      (Change::Never, _) if medal::is_on(&desk.draft) => ("With Medal it always shows the same", UiColor::Muted),
      (Change::Never, Some(Basis::Known | Basis::Similar)) => ("The real game changes while somebody plays. Choose Automatic for that", UiColor::Muted),
      (Change::Never, Some(Basis::OnlyName)) => ("The real game only shows its name and the timer, so nothing has to change", UiColor::Muted),
      (Change::Never, None) => ("Both lines always show the same", UiColor::Muted),
   }
}
