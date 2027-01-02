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
};

fn index(title: &str) -> u64 {
   GAMES.iter().position(|game| game.title == title).unwrap() as u64
}

fn open(title: &str) {
   click(view::OPEN_GAME, index(title));
   click(view::CHANGE, 1);
}

/// As if this much time was over, for what is live.
fn wait(seconds: u64) {
   desk().live.as_mut().unwrap().since -= seconds * 1000;
   desk().next_at = Some(now());
   super::super::changes::go_on();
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
   desk().live.as_mut().unwrap().since -= 100_000;
   let since = desk().live.as_ref().unwrap().since;
   click(view::PEOPLE, 2);
   assert!(!desk().is_draft_live() && desk().shown().1 >= 100);
   click(view::ACTIVATE, 0);
   assert_eq!((party(), desk().live.as_ref().unwrap().since), (Some([2, 5]), since));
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
   desk().live.as_mut().unwrap().since -= 40 * 3_600_000;
   restart();
   assert!(live().moment().is_over);
   assert!(now() - live().moment().timer_from(live().since, live().skipped) < 2_000);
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
