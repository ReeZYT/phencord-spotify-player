//! A few matches, and what comes after that.

use super::{
   super::{
      activity::Activity,
      desk::{
         self,
         desk,
         now,
      },
      games::{
         self,
         GAMES,
      },
      moments::{
         Change,
         at,
         end,
      },
      plan::Plan,
      saved,
      view,
   },
   Fresh,
   click,
   wait,
};

fn index(title: &str) -> u64 {
   GAMES.iter().position(|game| game.title == title).unwrap() as u64
}

fn open(title: &str) {
   click(view::OPEN_GAME, index(title));
   click(view::CHANGE, 1);
}

fn live_left() -> Option<u64> {
   desk().live.as_ref().unwrap().left()
}

#[test]
fn plays_as_many_matches_as_somebody_wants() {
   let games = GAMES.iter().filter(|game| game.play.is_some_and(|play| play.team.is_some()));
   assert_eq!(games.clone().count(), 12);
   for game in games {
      let most = game.play.unwrap().team.unwrap().most;
      for people in 0..=most {
         let activity = Activity {
            change: Change::LikeGame(game.title),
            plan: Plan { matches: 3, people, is_off: false },
            ..game.activity()
         };
         let plan = activity.shown_plan();
         for luck in 0..20 {
            let (mut now, mut last) = (0, 0);
            loop {
               let moment = at(&activity, plan, luck, now);
               assert!(moment.number >= last && moment.number <= 3, "{}", game.title);
               last = moment.number;
               if people > 0 && game.title != "PUBG" {
                  assert_eq!(moment.activity.party, Some([people, most]), "{}", game.title);
               }
               let Some(until) = moment.until else {
                  // The lobby stays there, with a timer of its own if the matches have one.
                  assert!(moment.is_over && moment.number == 3);
                  assert_eq!(end(&activity, plan, luck), Some(now));
                  assert!(moment.from == 0 || moment.from == now, "{}", game.title);
                  assert_eq!(moment.activity.problems(), []);
                  assert!(!moment.activity.state.contains("Queue"), "{}", game.title);
                  let later = at(&activity, plan, luck, now + 90_000);
                  assert_eq!(later, moment);
                  break;
               };
               assert!(!moment.is_over);
               now = until;
            }
            // Without an end it's the same until then.
            let endless = Plan { matches: 0, ..plan };
            assert_eq!(at(&activity, endless, luck, now - 1).activity, at(&activity, plan, luck, now - 1).activity);
            assert_eq!(end(&activity, endless, luck), None);
         }
      }
   }
}

#[test]
fn only_games_with_matches_have_a_plan() {
   let _fresh = Fresh::new();
   for title in ["VRChat", "osu!", "Minecraft", "Rust"] {
      click(view::OPEN_GAME, index(title));
      click(view::MATCHES, 3);
      assert_eq!(desk().draft.plan, Plan::default(), "{title}");
   }
   open("PUBG");
   click(view::MATCHES, 999);
   click(view::PEOPLE, 999);
   assert_eq!(desk().draft.shown_plan(), Plan { matches: 50, people: 4, is_off: false });
   click(view::MEDAL, 1);
   assert_eq!(desk().draft.shown_plan(), Plan::default());
}

#[test]
fn the_lobby_has_a_size_without_matches_too() {
   let _fresh = Fresh::new();
   let party = || desk().live.as_ref().unwrap().moment().activity.shown_party();
   click(view::OPEN_GAME, index("VALORANT"));
   click(view::CHANGE, 0);
   click(view::PEOPLE, 4);
   click(view::ACTIVATE, 0);
   assert_eq!((party(), desk().next_at), (Some([4, 5]), None));
   // The timer goes on, and the size is still there after a restart.
   wait(100);
   let since = desk().live.as_ref().unwrap().start.since;
   click(view::PEOPLE, 2);
   assert!(!desk().is_draft_live() && desk().shown().1 >= 100);
   click(view::ACTIVATE, 0);
   assert_eq!((party(), desk().live.as_ref().unwrap().start.since), (Some([2, 5]), since));
   let json = {
      let desk = desk();
      saved::to_json(&desk.own, desk.live.as_ref())
   };
   desk::load(&json);
   assert_eq!(party(), Some([2, 5]));
   // The matches have the same ones.
   click(view::CHANGE, 1);
   assert_eq!(desk().shown().0.activity.party, Some([2, 5]));
   click(view::CHANGE, 0);
   click(view::PEOPLE, 0);
   click(view::ACTIVATE, 0);
   assert_eq!(party(), None);

   // Nobody knows how many that could be.
   click(view::OPEN_GAME, index("Minecraft"));
   click(view::PEOPLE, 2);
   assert_eq!(desk().draft.party, None);
   // It's always like this in games that only show their name.
   click(view::OPEN_GAME, index("Counter-Strike 2"));
   click(view::PEOPLE, 3);
   assert_eq!(desk().shown().0.activity.party, Some([3, 5]));
   click(view::STOP, 0);
}

#[test]
fn what_stays_the_same_can_last() {
   let _fresh = Fresh::new();
   for (game, number) in GAMES.iter().zip(0..).filter(|(game, _)| game.play.is_some()) {
      let most = game.play.unwrap().team.map_or(0, |team| team.most);
      for people in 0..=most {
         click(view::OPEN_GAME, number);
         click(view::CHANGE, 1);
         click(view::PEOPLE, u64::from(people));
         // Somewhere in a match.
         for _ in 0..people + 3 {
            click(view::SKIP, 0);
         }
         click(view::CHANGE, 0);
         let draft = desk().draft.clone();
         println!("{}: {:?} {:?} {:?}", game.title, draft.details, draft.state, draft.party);
         let text = format!("{} {}", draft.details, draft.state);
         assert!(!text.contains(|c: char| c.is_ascii_digit()), "{}: {text}", game.title);
         assert!(["In Game", "In a Match", "In Match", "Queue", "Select", "Public", "Watching"].iter().all(|word| !text.contains(word)), "{}: {text}", game.title);
         if people > 0 {
            assert_eq!(draft.party, Some([people, most]), "{}", game.title);
         }
         // Choosing that again doesn't change anything, and neither does a restart.
         let chosen = draft.party.map_or(0, |[people, _]| people);
         click(view::PEOPLE, u64::from(chosen));
         assert!(desk().draft.looks_like(&draft), "{}", game.title);
         click(view::ACTIVATE, 0);
         let json = {
            let desk = desk();
            saved::to_json(&desk.own, desk.live.as_ref())
         };
         desk::load(&json);
         assert!(desk().draft.looks_like(&draft), "{}", game.title);
         click(view::STOP, 0);
      }
   }
   // What an older version has left there is right again.
   click(view::OPEN_GAME, index("VALORANT"));
   click(view::CHANGE, 0);
   click(view::ACTIVATE, 0);
   desk().live.as_mut().unwrap().activity.details = "Competitive (Lotus) 3 - 1".to_owned();
   let json = {
      let desk = desk();
      saved::to_json(&desk.own, desk.live.as_ref())
   };
   desk::load(&json);
   assert_eq!(desk().live.as_ref().unwrap().activity.details, "");
   // The same for a copy, but there you can write what you want.
   open("VALORANT");
   click(view::SAVE, 0);
   for _ in 0..4 {
      click(view::SKIP, 0);
   }
   click(view::CHANGE, 0);
   assert_eq!(desk().draft.details, "");
   click(view::STOP, 0);
}

#[test]
fn other_matches_begin_in_the_lobby() {
   let _fresh = Fresh::new();
   let moment = || desk().live.as_ref().unwrap().moment();
   let since = || desk().live.as_ref().unwrap().start.since;
   let is_in_lobby = || moment().number == 1 && moment().from == 0;
   open("Fortnite");
   click(view::ACTIVATE, 0);
   wait(4 * 3_600);
   assert!(moment().number > 3);
   // Nobody can come into the lobby in the middle of a match. The timer goes on.
   let first = since();
   click(view::PEOPLE, 3);
   assert!(desk().shown().1 >= 4 * 3_600 && desk().reached() == 0);
   click(view::ACTIVATE, 0);
   assert!(is_in_lobby() && since() == first && desk().is_draft_live());
   // The same after it has stayed the same, or was recorded.
   for (key, other, back) in [(view::CHANGE, 0, 1), (view::MEDAL, 1, 0)] {
      wait(3_600);
      let first = since();
      click(key, other);
      click(view::ACTIVATE, 0);
      assert!(desk().next_at.is_none());
      assert_eq!(since(), first);
      wait(3_600);
      click(key, back);
      click(view::ACTIVATE, 0);
      assert!(is_in_lobby() && desk().is_draft_live());
   }
   // More matches don't change the one that is going on.
   click(view::MATCHES, 20);
   click(view::ACTIVATE, 0);
   wait(600);
   let shown = moment().activity;
   click(view::MATCHES, 30);
   click(view::ACTIVATE, 0);
   assert_eq!(moment().activity.state, shown.state);
   // After turning it off it begins again, even if the window was open the whole time.
   click(view::STOP, 0);
   assert_eq!(desk().reached(), 0);
}

#[test]
fn matches_end_when_the_real_ones_do() {
   let scores = |title: &str, people: u32, split: &str| {
      let activity = Activity { change: Change::LikeGame(games::find(title).unwrap().title), ..games::find(title).unwrap().activity() };
      let plan = Plan { matches: 1, people, is_off: false };
      let mut all = Vec::new();
      for luck in 0..600 {
         let (mut now, last) = (0, end(&activity, plan, luck).unwrap());
         while now < last {
            let moment = at(&activity, plan, luck, now);
            let text = format!("{} {}", moment.activity.details, moment.activity.state);
            if let Some((ours, theirs)) = text.trim().rsplit_once(split) {
               let ours: u32 = ours.rsplit(' ').next().unwrap().parse().unwrap();
               let theirs: u32 = theirs.trim().parse().unwrap();
               all.push((ours.max(theirs), ours.min(theirs)));
            }
            now = moment.until.unwrap();
         }
      }
      all
   };
   assert!(scores("VALORANT", 2, " - ").iter().all(|(most, least)| *most < 13 || most - least < 2));
   assert!(scores("VALORANT", 4, " - ").iter().all(|(most, _)| *most < 13));
   let counter_strike = scores("Counter-Strike 2", 0, " : ");
   // That goes on in overtime.
   assert!(counter_strike.contains(&(14, 12)) && counter_strike.contains(&(15, 14)));
   assert!(!counter_strike.contains(&(16, 14)) && !counter_strike.contains(&(13, 11)));
   assert!(scores("Rainbow Six Siege", 0, " - ").iter().all(|(most, least)| *most < 4 || (*most, *least) == (4, 3) || (*most, *least) == (4, 4)));
   // And none of them takes longer than a real one could.
   for (title, minutes) in [("Fortnite", 30), ("Apex Legends", 30), ("Call of Duty", 35), ("PUBG", 45), ("Rocket League", 14), ("Rainbow Six Siege", 55), ("League of Legends", 65)] {
      let activity = Activity { change: Change::LikeGame(games::find(title).unwrap().title), ..games::find(title).unwrap().activity() };
      let plan = Plan { matches: 1, ..Plan::default() };
      for luck in 0..600 {
         let time = end(&activity, plan, luck).unwrap() / 60;
         assert!((3..=minutes).contains(&time), "{title}: {time}");
      }
   }
}

#[test]
fn turns_off_after_the_last_match() {
   let _fresh = Fresh::new();
   open("VALORANT");
   click(view::MATCHES, 2);
   click(view::PEOPLE, 3);
   click(view::AFTER, 1);
   click(view::ACTIVATE, 0);
   assert!(desk().is_draft_live());
   let left = live_left().unwrap();
   wait(left - 5);
   assert_eq!(desk().live.as_ref().unwrap().moment().number, 2);
   assert!(desk().next_at.is_some());
   wait(6);
   assert!(desk().live.is_none() && desk().next_at.is_none());
   assert_eq!(desk().notice(), Some("The last match is over, others don't see it anymore"));
   // The next time it begins with the first one.
   click(view::ACTIVATE, 0);
   assert_eq!(desk().live.as_ref().unwrap().moment().number, 1);
   assert!(live_left().unwrap() > 1_000);
   click(view::STOP, 0);
}

#[test]
fn stays_in_the_lobby_after_the_last_match() {
   let _fresh = Fresh::new();
   open("League of Legends");
   click(view::MATCHES, 1);
   click(view::ACTIVATE, 0);
   wait(live_left().unwrap() + 100);
   let moment = || desk().live.as_ref().unwrap().moment();
   assert!(moment().is_over && desk().next_at.is_none() && desk().is_draft_live());
   assert_eq!(moment().activity.state, "");

   // Two more begin in the lobby, and not in the middle of something.
   click(view::MATCHES, 3);
   assert!(!desk().shown().0.is_over && !desk().is_draft_live());
   assert_eq!(desk().reached(), 0);
   click(view::ACTIVATE, 0);
   assert_eq!((moment().number, moment().is_over), (1, false));
   assert!(desk().is_draft_live());

   // The same ones can be played once more.
   wait(live_left().unwrap() + 100);
   assert!(moment().is_over);
   click(view::AGAIN, 0);
   assert!(!desk().shown().0.is_over && !desk().is_draft_live() && moment().is_over);
   click(view::ACTIVATE, 0);
   assert!(!moment().is_over && desk().is_draft_live());
   click(view::STOP, 0);
}

#[test]
fn ends_after_the_match_that_is_going_on() {
   let _fresh = Fresh::new();
   open("PUBG");
   click(view::ACTIVATE, 0);
   assert_eq!(live_left(), None);
   while desk().live.as_ref().unwrap().moment().number < 3 {
      wait(60);
   }
   let shown = desk().live.as_ref().unwrap().moment().activity;
   click(view::LAST_MATCH, 0);
   let left = live_left().unwrap();
   assert_eq!(desk().live.as_ref().unwrap().moment().activity, shown);
   assert!(desk().is_draft_live());
   assert_eq!(desk().left(), Some(left));
   // The second click takes it back.
   click(view::LAST_MATCH, 0);
   assert_eq!(live_left(), None);
   click(view::LAST_MATCH, 0);
   // Another preset doesn't change that.
   open("Rust");
   wait(left + 1);
   assert!(desk().live.is_none());
   click(view::LAST_MATCH, 0);

   // Nothing to end here.
   click(view::ACTIVATE, 0);
   click(view::LAST_MATCH, 0);
   assert_eq!(desk().live.as_ref().unwrap().last, None);
   click(view::STOP, 0);
}

#[test]
fn goes_on_after_a_restart() {
   let _fresh = Fresh::new();
   let restart = || {
      let json = {
         let desk = desk();
         saved::to_json(&desk.own, desk.live.as_ref())
      };
      desk::load(&json);
   };
   open("Fortnite");
   click(view::MATCHES, 4);
   click(view::PEOPLE, 2);
   click(view::ACTIVATE, 0);
   // The lobby before every match takes at least a minute.
   wait(200);
   let live = || desk().live.clone().unwrap();
   let before = live();
   restart();
   assert_eq!(live(), before);
   assert_eq!(desk().draft.plan, Plan { matches: 4, people: 2, is_off: false });

   // All matches were over while Discord was closed.
   desk().live.as_mut().unwrap().start.began -= 40 * 3_600_000;
   restart();
   assert!(live().moment().is_over);
   assert!(now() - live().moment().timer_from(live().start) < 2_000);
   click(view::LAST_MATCH, 0);
   click(view::AFTER, 1);
   desk().live.as_mut().unwrap().activity.plan.is_off = true;
   restart();
   assert!(desk().live.is_none());

   // It's a part of your own presets.
   open("Apex Legends");
   click(view::MATCHES, 2);
   click(view::SAVE, 0);
   restart();
   assert_eq!(desk().own[0].activity.plan.matches, 2);
   assert!(games::find("Apex Legends").unwrap().activity().plan == Plan::default());
}

#[test]
fn the_preview_shows_the_end() {
   let _fresh = Fresh::new();
   click(view::OPEN, 0);
   open("Rocket League");
   click(view::MATCHES, 1);
   click(view::AFTER, 1);
   while !desk().shown().0.is_over {
      click(view::SKIP, 0);
   }
   assert!(view::window().is_some());
   // It begins with the first match then.
   click(view::ACTIVATE, 0);
   assert!(desk().live.as_ref().is_some_and(|live| !live.moment().is_over));
   while !desk().shown().0.is_over {
      click(view::SKIP, 0);
   }
   assert!(desk().live.is_some());
   click(view::AGAIN, 0);
   assert!(desk().is_draft_live());
   click(view::STOP, 0);
}
