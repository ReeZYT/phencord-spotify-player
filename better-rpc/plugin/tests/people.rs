//! What others play, and how it becomes a preset.

use std::collections::HashSet;

use serde_json::{
   Value,
   json,
};

use super::{
   super::{
      BetterRpc,
      DOTS,
      SPEC,
      USERNAME,
      activity::{
         Activity,
         App,
         Kind,
      },
      cards,
      copied::Copied,
      desk::{
         Source,
         desk,
         now,
      },
      people,
      moments::Change,
      plan::Plan,
      view,
   },
   Fresh,
   click,
   config,
};
use crate::{
   plugins::api::{
      NativePlugin as _,
      PluginContext,
      UiTarget,
      menus::{
         MenuKind,
         MenuTarget,
      },
   },
   ui_tap::{
      TestNodeSpec,
      with_test_ui_node,
   },
};

const MIA: u64 = 100_000_000_000_000_010;
const LEO: u64 = 200_000_000_000_000_020;
const OTHER: u64 = 300_000_000_000_000_030;

fn game(name: &str) -> Value {
   json!({ "type": 0, "name": name, "timestamps": { "start": 1 }, "application_id": "530196305138417685" })
}

fn activities(user: u64) -> Vec<Copied> {
   people::everything().into_iter().filter(|(other, _)| *other == user).map(|(_, copied)| copied).collect()
}

fn names(user: u64) -> Vec<String> {
   activities(user).into_iter().map(|copied| copied.activity.name).collect()
}

fn update(user: u64, activities: &Value) {
   people::listen("PRESENCE_UPDATE", &json!({ "user": { "id": user.to_string() }, "activities": activities }));
}

#[test]
fn knows_what_others_play() {
   let _fresh = Fresh::new();
   people::listen("READY", &json!({}));
   let friend = json!({ "user_id": MIA.to_string(), "activities": [game("PUBG: BATTLEGROUNDS")] });
   people::listen("READY_SUPPLEMENTAL", &json!({ "merged_presences": { "friends": [friend], "guilds": [[], []] } }));
   assert_eq!(names(MIA), ["PUBG: BATTLEGROUNDS"]);
   let member = json!({ "member": { "user": { "id": LEO.to_string() }, "presence": {
      "user": { "id": LEO.to_string() },
      "activities": [{ "type": 4, "name": "Custom Status", "state": "Hi" }, { "type": 2, "name": "Spotify" }, game("Rust")],
   } } });
   people::listen("GUILD_MEMBER_LIST_UPDATE", &json!({ "ops": [{ "op": "SYNC", "items": [{ "group": {} }, member] }] }));
   // A status is nothing to play.
   assert_eq!(names(LEO), ["Spotify", "Rust"]);
   update(MIA, &json!([]));
   assert!(names(MIA).is_empty());
   people::listen("MESSAGE_CREATE", &json!({ "user_id": MIA, "activities": [game("Rust")] }));
   assert!(names(MIA).is_empty());
   people::listen("READY", &json!({}));
   assert!(names(LEO).is_empty());
}

#[test]
fn saves_what_somebody_plays() {
   let _fresh = Fresh::new();
   let mut pubg = game("PUBG: BATTLEGROUNDS");
   pubg["details"] = "Erangel, 2/2".into();
   pubg["state"] = "duo".into();
   pubg["party"] = json!({ "id": "x", "size": [2, 4] });
   pubg["assets"] = json!({
      "large_image": "1159414173957116055",
      "large_text": "Erangel",
      "small_image": "mp:external/abc/https/a.de/b.png",
   });
   update(MIA, &json!([pubg, game("Rust"), game("Some new game")]));
   let all = activities(MIA);
   for _ in 0..2 {
      people::keep(all[0].clone());
      // The same one isn't saved twice.
      assert_eq!(desk().own.len(), 1);
   }
   assert_eq!(desk().opened, Source::Own(1));
   let saved = desk().draft.clone();
   assert_eq!(saved.problems(), []);
   assert_eq!(saved, Activity {
      title: "PUBG".to_owned(),
      name: "PUBG: BATTLEGROUNDS".to_owned(),
      details: "Erangel, 2/2".to_owned(),
      state: "duo".to_owned(),
      party: Some([2, 4]),
      kind: Kind::Playing,
      has_timer: true,
      large: "https://cdn.discordapp.com/app-assets/530196305138417685/1159414173957116055.png".to_owned(),
      large_text: "Erangel".to_owned(),
      app: Some(App { id: 530_196_305_138_417_685, name: "PUBG: BATTLEGROUNDS".to_owned() }),
      small: "https://media.discordapp.net/external/abc/https/a.de/b.png".to_owned(),
      // Nobody is in the same round forever.
      change: Change::LikeGame("PUBG"),
      plan: Plan { people: 2, ..Plan::default() },
      ..Activity::default()
   });
   assert_eq!(desk().shown().0.activity.details, "In Lobby");
   // The exact texts are still there.
   click(view::CHANGE, 0);
   assert_eq!(desk().shown().0.activity.details, "Erangel, 2/2");
   // Without an own picture it gets the one of the game.
   people::keep(all[1].clone());
   assert!(desk().draft.large.contains("/app-icons/"));
   people::keep(all[2].clone());
   assert_eq!(desk().draft.name, "Some new game");
   // Nobody knows this one, so it keeps its application.
   assert_eq!(desk().draft.app().as_deref(), Some("530196305138417685"));
   desk().draft.name = "My own game".to_owned();
   assert_eq!(desk().draft.app(), None);
   assert_eq!(desk().own.len(), 3);
   update(MIA, &json!([]));
}

#[test]
fn long_links_are_shorter_or_gone() {
   let _fresh = Fresh::new();
   let with = |picture: String| {
      let mut game = game("Some game");
      game["assets"] = json!({ "large_image": picture });
      update(MIA, &json!([game]));
      let [copied] = activities(MIA).try_into().unwrap();
      update(MIA, &json!([]));
      assert_eq!(copied.activity.problems(), []);
      copied.activity.large
   };
   let (hash, name) = ("h".repeat(60), "n".repeat(190));
   assert_eq!(with(format!("mp:external/{hash}/https/a.de/{name}.png")), format!("https://a.de/{name}.png"));
   assert_eq!(with(format!("mp:external/{hash}/http/a.de/{name}.png")), "");
   assert_eq!(with("spotify:ab12".to_owned()), "https://i.scdn.co/image/ab12");
   assert_eq!(with("twitch:somebody".to_owned()), "");
}

/// Draws something in a profile.
fn draw(target: UiTarget, id: &str) {
   let node = TestNodeSpec {
      target,
      id_name: Some(id),
      id_number: None,
      label: None,
      background_rgb: None,
      own_path: &[],
      around_path: &[],
      child_count: 1,
   };
   with_test_ui_node(&node, |node| BetterRpc.on_ui(node, &PluginContext::new(&SPEC, &config())));
}

const PROFILE: usize = 9;

/// Discord draws a profile with these cards, and something else around them. The numbers say
/// what is in what.
fn draw_cards(cards: &[&[&str]]) {
   cards::leave_menus();
   for round in 0..2 {
      cards::wrote(vec![7, PROFILE], 1, "Somebody");
      for (texts, number) in cards.iter().zip(1..) {
         let card = number * 100;
         assert_eq!(cards::drew(vec![card + 1, card + 2, card, PROFILE]), round == 0 && number == 1);
         for (text, line) in texts.iter().zip(0..) {
            cards::wrote(vec![card + 10 + line, card + 3, card, PROFILE], 1, text);
         }
      }
      cards::drew(vec![901, 900, PROFILE]);
      cards::wrote(vec![903, 900, PROFILE], 1, "Call of Duty");
      for number in 0..12 {
         cards::wrote(vec![950 + number, PROFILE], 1, &format!("Friend {number}"));
      }
   }
}

/// A click on the dots of a card, counted from 1.
fn click_on(number: u64) {
   click(view::DOTS, number * 100 + 1);
}

fn menu() -> HashSet<String> {
   HashSet::from(["view game profile".to_owned(), "report".to_owned()])
}

fn labels() -> Vec<String> {
   cards::rows(&target()).into_iter().map(|row| row.label).collect()
}

fn target() -> MenuTarget {
   let mut target = MenuTarget::new(MenuKind::Role);
   target.menu_id = Some(cards::MENU.to_owned());
   target
}

#[test]
fn the_row_stays_while_the_menu_is_open() {
   let _fresh = Fresh::new();
   update(MIA, &json!([game("Rust")]));
   draw_cards(&[&["Spielt", "Rust", "0:42"]]);
   click_on(1);
   let other = HashSet::from(["mute channel".to_owned()]);
   assert!(!cards::is_opened(&HashSet::new()));
   for _ in 0..1_000 {
      assert!(cards::is_opened(&menu()));
   }
   // Neither another menu nor the time after the click changes that.
   assert!(!cards::is_opened(&other));
   std::thread::sleep(std::time::Duration::from_millis(3_100));
   assert!(cards::is_opened(&menu()));
   assert_eq!(labels(), ["Save Rust as preset"]);

   // Without a menu right after the click, later ones are something else.
   click_on(1);
   std::thread::sleep(std::time::Duration::from_millis(3_100));
   assert!(!cards::is_opened(&menu()));
   // Nobody is known to do this.
   draw_cards(&[&["Chess"]]);
   click_on(1);
   assert!(!cards::is_opened(&menu()) && labels().is_empty());
   update(MIA, &json!([]));
}

#[test]
fn only_offers_what_is_on_the_card() {
   let _fresh = Fresh::new();
   let league = |mode: &str, ago: u64| {
      let mut league = game("League of Legends");
      league["details"] = mode.into();
      league["timestamps"]["start"] = (now() - ago * 1_000).into();
      league
   };
   update(MIA, &json!([league("ARAM: Mayhem", 33_613), game("Rust")]));
   update(LEO, &json!([league("ARAM: Mayhem", 60), league("Swiftplay", 90)]));
   update(OTHER, &json!([game("Call of Duty")]));
   let saved = |number| {
      click_on(number);
      let rows = cards::rows(&target());
      assert!(rows.len() <= 1);
      rows.first().map(|row| {
         (row.on_click)(target());
         let draft = desk().draft.clone();
         [draft.name, draft.details]
      })
   };
   let some = |name: &str, details: &str| Some([name.to_owned(), details.to_owned()]);
   draw_cards(&[&["Spielt gerade", "League of Legends", "Swiftplay", "1:31"], &["Rust", "5:00"]]);
   assert_eq!(saved(1), some("League of Legends", "Swiftplay"));
   assert_eq!(saved(2), some("Rust", ""));
   draw_cards(&[&["League of Legends", "ARAM: Mayhem", "9:20:13"], &["Chess", "0:10"]]);
   assert_eq!(saved(1), some("League of Legends", "ARAM: Mayhem"));
   // Not what somebody has played before, that's in the same profile.
   assert_eq!(saved(2), None);
   draw_cards(&[&["Chess", "0:10"]]);
   assert_eq!(saved(1), None);
   // The lines of the one on top can be newer than the card.
   draw(USERNAME, &format!("profile-open-username-{MIA}"));
   draw_cards(&[&["League of Legends", "Ranked Flex"]]);
   assert_eq!(saved(1), some("League of Legends", "ARAM: Mayhem"));
   // Without any texts it's only clear if somebody does one thing.
   draw_cards(&[&[]]);
   assert_eq!(saved(1), None);
   update(MIA, &json!([game("Rust")]));
   assert_eq!(saved(1), some("Rust", ""));
   for user in [MIA, LEO, OTHER] {
      update(user, &json!([]));
   }
}

#[test]
fn a_number_around_the_dots_says_who_it_is() {
   let _fresh = Fresh::new();
   update(MIA, &json!([game("Rust")]));
   draw(DOTS, &format!("activity-card-menu-{MIA}-5"));
   assert_eq!(people::on_top(None), Some(MIA));
   draw(USERNAME, &format!("profile-open-username-{LEO}"));
   draw(DOTS, "activity-card-menu-12");
   assert_eq!(people::on_top(None), Some(LEO));
   update(MIA, &json!([]));
}

#[test]
fn only_reads_while_there_is_a_profile() {
   let _fresh = Fresh::new();
   update(MIA, &json!([game("Rust")]));
   draw_cards(&[&["Rust"]]);
   std::thread::sleep(std::time::Duration::from_millis(2_100));
   // The profile hasn't changed since then, that's still it.
   cards::wrote(vec![5], 1, "Something in a chat");
   click_on(1);
   assert_eq!(labels(), ["Save Rust as preset"]);
   // A new one has nothing of it.
   assert!(cards::drew(vec![201, 202, 200, PROFILE]));
   click_on(2);
   assert!(labels().is_empty());
   update(MIA, &json!([]));
}

#[test]
fn leaves_other_menus_alone() {
   let _fresh = Fresh::new();
   update(MIA, &json!([game("Rust")]));
   draw_cards(&[&["Rust"]]);
   click_on(1);
   assert_eq!(labels().len(), 1);
   for kind in [MenuKind::User, MenuKind::Role, MenuKind::Message] {
      let mut target = MenuTarget::new(kind);
      target.user_id = Some(MIA);
      assert!(cards::rows(&target).is_empty());
   }
   assert_eq!(BetterRpc.ui_targets().iter().filter(|target| format!("{target:?}").contains("profile-more")).count(), 0);
   update(MIA, &json!([]));
}
