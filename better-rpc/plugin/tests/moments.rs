//! What changes by itself.

use std::collections::HashSet;

use super::{
   super::{
      activity::{
         Activity,
         Input,
      },
      desk::{
         desk,
         now,
      },
      games::{
         self,
         GAMES,
      },
      matches::Basis,
      medal,
      moments::{
         Change,
         Pace,
         at,
      },
      plan::Plan,
      typing,
      view,
   },
   Fresh,
   click,
};

const HOUR: u64 = 60 * 60;
const STEPS: Change = Change::Steps { is_random: false, pace: Pace::Normal };

fn index(title: &str) -> u64 {
   GAMES.iter().position(|game| game.title == title).unwrap() as u64
}

/// The game, and that it changes.
fn playing(title: &'static str) -> Activity {
   Activity {
      change: Change::LikeGame(title),
      ..games::find(title).unwrap().activity()
   }
}

/// Everything that others see in this time.
fn all(activity: &Activity, start: u64, time: u64) -> Vec<(Activity, u64)> {
   let (mut all, mut now) = (Vec::new(), 0);
   while now < time {
      let moment = at(activity, activity.shown_plan(), start, now);
      let until = moment.until.unwrap();
      assert!(until > now && moment.from <= now);
      // The same for the whole time.
      assert_eq!(moment, at(activity, activity.shown_plan(), start, until - 1));
      all.push((moment.activity, until - now));
      now = until;
   }
   all
}

#[test]
fn games_change_like_somebody_plays_them() {
   for game in GAMES.iter().filter(|game| game.play.is_some()) {
      let activity = playing(game.title);
      let mut texts = HashSet::new();
      for start in 0..12 {
         for (shown, seconds) in all(&activity, start * 7_919, 10 * HOUR) {
            let fixed = Activity {
               change: Change::Never,
               ..shown.clone()
            };
            assert_eq!(fixed.problems(), [], "{}: {fixed:?}", game.title);
            assert!((15..HOUR).contains(&seconds), "{}: {seconds} s", game.title);
            phencord_wasm_host::security_v2::validate_public_https_url(&shown.large, 256).unwrap();
            texts.insert((shown.details, shown.state));
         }
      }
      assert!(texts.len() > 2, "{}: {texts:?}", game.title);
   }
}

#[test]
fn a_match_makes_sense() {
   // Maps only change in the lobby, and nobody comes back to life.
   let mut last = (String::new(), 0);
   for (shown, _) in all(&playing("PUBG"), 1, 20 * HOUR) {
      let parts: Vec<_> = shown.details.split(", ").collect();
      if parts == ["In Lobby"] {
         last = (String::new(), u64::MAX);
         continue;
      }
      let alive = parts.last().unwrap().split('/').next().unwrap().parse().unwrap();
      assert!(last.0.is_empty() || last.0 == parts[0], "{last:?} {parts:?}");
      assert!((1..=last.1).contains(&alive) || last.0.is_empty(), "{last:?} {parts:?}");
      last = (parts[0].to_owned(), alive);
   }
   // Somebody needs 13 rounds.
   let scores = all(&playing("VALORANT"), 2, 20 * HOUR).into_iter().filter_map(|(shown, _)| {
      let (_, score) = shown.details.split_once(") ")?;
      let (ours, theirs) = score.split_once(" - ")?;
      Some([ours.parse::<u64>().unwrap(), theirs.parse().unwrap()])
   });
   for [ours, theirs] in scores {
      assert!(ours.max(theirs) < 13 || ours.abs_diff(theirs) < 2);
   }
}

#[test]
fn only_changes_what_the_real_game_shows() {
   for game in GAMES {
      let (activity, basis) = (game.activity(), game.play.map(|play| play.basis));
      let is_known = matches!(basis, Some(Basis::Known | Basis::Similar));
      assert_eq!(activity.change() != Change::Never, is_known, "{}", game.title);
      assert!(activity.details.is_empty() && activity.state.is_empty());
   }
}

#[test]
fn goes_through_your_own_texts() {
   let mut activity = Activity {
      name: "My game".to_owned(),
      details: "Lobby | In a match | Level {3-5}".to_owned(),
      state: "Alone | With friends".to_owned(),
      change: STEPS,
      ..Activity::default()
   };
   assert_eq!(activity.problems(), []);
   let shown = all(&activity, 9, 3 * HOUR);
   let texts: Vec<_> = shown.iter().take(4).map(|(shown, _)| [shown.details.as_str(), &shown.state]).collect();
   assert_eq!(texts[0], ["Lobby", "Alone"]);
   assert_eq!(texts[1], ["In a match", "With friends"]);
   assert!(["Level 3", "Level 4", "Level 5"].contains(&texts[2][0]));
   assert_eq!(texts[2][1], "Alone");
   assert_eq!(texts[3], ["Lobby", "With friends"]);
   assert!(shown.iter().all(|(_, seconds)| (5 * 60..=10 * 60).contains(seconds)));

   activity.change = Change::Steps { is_random: true, pace: Pace::Quick };
   let shown: Vec<_> = all(&activity, 9, 9 * HOUR).into_iter().map(|(shown, _)| (shown.details, shown.state)).collect();
   assert_eq!(shown.iter().collect::<HashSet<_>>().len(), 5 * 2);
   // Every step is another one.
   assert!(shown.windows(2).all(|pair| pair[0] != pair[1] || pair[0].0.starts_with("Level")));

   // Broken numbers stay as they are, and every text has to be long enough.
   activity.details = "{5} {a-b} {1-2".to_owned();
   assert_eq!(at(&activity, Plan::default(), 0, 0).activity.details, "{5} {a-b} {1-2");
   activity.details = "Lobby | x".to_owned();
   assert_eq!(activity.problems().first().map(|(input, _)| *input), Some(Input::Details));
   // Many short ones are fine, others never see them together.
   activity.details = "In a match | ".repeat(30) + "Lobby";
   assert_eq!(activity.problems(), []);
}

#[test]
fn locks_what_changes() {
   let _fresh = Fresh::new();
   click(view::OPEN_GAME, index("PUBG"));
   click(view::SAVE, 0);
   for input in [Input::Details, Input::State, Input::Large] {
      typing::focus(Some(input));
      assert_eq!(desk().typing, None);
   }
   typing::focus(Some(Input::Name));
   typing::go_on(false);
   assert_eq!(desk().typing, Some(Input::Small));
   typing::leave();

   // The preview goes on without the live one.
   click(view::ACTIVATE, 0);
   assert!(desk().is_draft_live() && desk().next_at.is_some());
   let (first, _) = desk().shown();
   click(view::SKIP, 0);
   let (second, time) = desk().shown();
   assert_ne!(first.activity, second.activity);
   assert!(time <= 1 && !desk().is_draft_live());

   // Without it, somebody can type again and begins with the same texts.
   click(view::CHANGE, Change::Never.number());
   let draft = desk().draft.clone();
   assert_eq!(draft.details, second.activity.details);
   assert!(!draft.is_locked(Input::Details) && !draft.details.is_empty());
   typing::focus(Some(Input::Details));
   assert_eq!(desk().typing, Some(Input::Details));
   click(view::CHANGE, 1);
   assert_eq!(desk().draft.change(), Change::LikeGame("PUBG"));
}

#[test]
fn others_see_what_the_preview_has_reached() {
   let _fresh = Fresh::new();
   let shown = || desk().shown();
   // What is sent right now.
   let live = || {
      let live = desk().live.clone().unwrap();
      let moment = live.moment();
      let time = now().saturating_sub(moment.timer_from(live.since, live.skipped)) / 1000;
      (moment, time)
   };
   for title in ["VRChat", "PUBG"] {
      click(view::OPEN_GAME, index(title));
      click(view::SKIP, 0);
      let first = shown();
      click(view::ACTIVATE, 0);
      // It's the same for both, and nothing jumps back.
      assert_eq!((live(), shown()), (first.clone(), first.clone()), "{title}");
      for _ in 0..5 {
         click(view::SKIP, 0);
         let next = shown();
         assert_ne!(next, first);
         click(view::ACTIVATE, 0);
         assert_eq!((live(), shown()), (next.clone(), next), "{title}");
         assert!(desk().is_draft_live());
      }
      let next_at = desk().next_at.unwrap();
      let (since, skipped) = desk().live.as_ref().map(|live| (live.since, live.skipped)).unwrap();
      assert_eq!(next_at, (live().0.until.unwrap() - skipped) * 1000 + since);
   }
   // Without that the timer starts with the click.
   click(view::OPEN_GAME, index("VRChat"));
   click(view::STOP, 0);
   desk().restart();
   desk().since -= 5_000;
   let moment = shown().0;
   click(view::ACTIVATE, 0);
   assert!(live().1 <= 1);
   assert_eq!(live().0.activity, moment.activity);
}

#[test]
fn the_timer_counts_from_when_it_was_activated() {
   let _fresh = Fresh::new();
   let time = || desk().shown().1;
   let since = || desk().live.as_ref().unwrap().since;
   for title in ["VRChat", "Counter-Strike 2", "osu!"] {
      click(view::OPEN_GAME, index(title));
      click(view::CHANGE, 1);
      click(view::SKIP, 0);
      desk().since -= 50_000;
      click(view::ACTIVATE, 0);
      assert!(time() <= 1, "{title}");
      desk().live.as_mut().unwrap().since -= 100_000;
      let first = since();
      for _ in 0..20 {
         click(view::SKIP, 0);
         assert!((100..=102).contains(&time()), "{title}");
         click(view::ACTIVATE, 0);
         assert!((100..=102).contains(&time()) && since() == first, "{title}");
      }
   }
   // A match has its own one, and the lobby before the first one doesn't.
   click(view::OPEN_GAME, index("PUBG"));
   click(view::ACTIVATE, 0);
   desk().live.as_mut().unwrap().since -= 10_000;
   assert!((10..=11).contains(&time()));
   click(view::SKIP, 0);
   click(view::ACTIVATE, 0);
   assert!(time() <= 1);
   click(view::STOP, 0);
}

#[test]
fn own_presets_can_change_as_well() {
   let _fresh = Fresh::new();
   click(view::OPEN_GAME, index("League of Legends"));
   click(view::SAVE, 0);
   assert_eq!(desk().draft.change(), Change::LikeGame("League of Legends"));

   click(view::NEW, 0);
   // It doesn't know the game yet.
   click(view::CHANGE, 1);
   assert_eq!(desk().draft.change(), Change::Never);
   desk().draft.name = "valorant".to_owned();
   click(view::CHANGE, 1);
   assert_eq!(desk().draft.change(), Change::LikeGame("VALORANT"));
   click(view::CHANGE, STEPS.number());
   assert_eq!(desk().draft.change(), STEPS);
   desk().draft.details = "Aiming | Shooting".to_owned();
   click(view::ACTIVATE, 0);
   assert!(desk().next_at.is_some());

   // Medal always shows the same, and goes away if something should change.
   click(view::MEDAL, 1);
   click(view::ACTIVATE, 0);
   assert!(desk().next_at.is_none());
   click(view::CHANGE, STEPS.number());
   assert!(!medal::is_on(&desk().draft));
   click(view::STOP, 0);
   assert!(desk().next_at.is_none());
}
