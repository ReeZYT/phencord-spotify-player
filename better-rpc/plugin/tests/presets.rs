//! The presets, and what others see of them.

use std::collections::HashSet;

use phencord_sdk::types_v2_system::RpcButton;

use super::{
   super::{
      activity::{
         Activity,
         Button,
         Input,
         Kind,
         is_app_id,
      },
      desk::{
         Source,
         desk,
      },
      games::GAMES,
      medal,
      moments::Change,
      pictures,
      saved,
      view,
   },
   APP_ID,
   Fresh,
   click,
};

fn game(title: &str) -> u64 {
   GAMES.iter().position(|game| game.title == title).unwrap() as u64
}

fn live_name() -> Option<String> {
   desk().live.as_ref().map(|live| live.activity.name.clone())
}

#[test]
fn every_game_can_be_activated() {
   let mut titles = HashSet::new();
   for game in GAMES {
      let activity = game.activity();
      assert_eq!(activity.problems(), [], "{}", game.title);
      assert!(titles.insert(game.title), "{} is there twice", game.title);
      assert!(activity.has_timer && !activity.large.is_empty());
      phencord_wasm_host::security_v2::validate_public_https_url(&activity.large, 256).unwrap();
   }
   for title in ["Roblox", "Counter-Strike 2", "League of Legends", "Minecraft"] {
      assert!(titles.contains(title));
   }
}

#[test]
fn others_only_see_what_was_activated() {
   let _fresh = Fresh::new();
   click(view::OPEN_GAME, game("Minecraft"));
   desk().draft.details = "Building a castle".to_owned();
   assert_eq!(live_name(), None);
   click(view::ACTIVATE, 0);
   assert_eq!(live_name().as_deref(), Some("Minecraft"));
   assert!(desk().is_draft_live());

   // Neither changes nor another preset are live before the next click.
   desk().live.as_mut().unwrap().start.since = 5;
   desk().draft.details = "Mining".to_owned();
   assert!(!desk().is_draft_live());
   assert_eq!(desk().live.as_ref().unwrap().activity.details, "Building a castle");
   click(view::ACTIVATE, 0);
   assert_eq!(desk().live.as_ref().unwrap().activity.details, "Mining");
   assert_eq!(desk().live.as_ref().unwrap().start.since, 5);
   click(view::OPEN_GAME, game("Rust"));
   assert_eq!(live_name().as_deref(), Some("Minecraft"));
   // The timer starts again with something else.
   click(view::ACTIVATE, 0);
   assert_eq!(live_name().as_deref(), Some("Rust"));
   assert!(desk().live.as_ref().unwrap().start.since > 5);
   click(view::STOP, 0);
   assert_eq!(live_name(), None);
}

#[test]
fn nothing_wrong_is_activated() {
   let _fresh = Fresh::new();
   click(view::NEW, 0);
   click(view::ACTIVATE, 0);
   assert_eq!(live_name(), None);
   desk().draft.name = "My game".to_owned();
   click(view::ACTIVATE, 0);
   assert!(live_name().is_some());

   let problem = |change: fn(&mut Activity)| {
      let mut activity = GAMES[0].activity();
      change(&mut activity);
      activity.problems().first().map(|(input, _)| *input)
   };
   assert_eq!(problem(|_| {}), None);
   assert_eq!(problem(|activity| activity.details = "x".to_owned()), Some(Input::Details));
   assert_eq!(problem(|activity| activity.state = "x".repeat(129)), Some(Input::State));
   assert_eq!(problem(|activity| activity.large = "http://a.de/b.png".to_owned()), Some(Input::Large));
   assert_eq!(problem(|activity| activity.large = "imgur.com/b.png".to_owned()), Some(Input::Large));
   assert_eq!(problem(|activity| activity.small = format!("https://a.de/{}", "b".repeat(250))), Some(Input::Small));
   assert_eq!(problem(|activity| activity.small = "my_logo".to_owned()), None);
   assert_eq!(problem(|activity| activity.buttons[0].text = "Join".to_owned()), Some(Input::FirstUrl));
   assert_eq!(problem(|activity| activity.buttons[1].url = "https://a.de".to_owned()), Some(Input::SecondButton));
}

#[test]
fn needs_an_application() {
   let _fresh = Fresh::new();
   desk().app_id.clear();
   click(view::NEW, 0);
   desk().draft.name = "My game".to_owned();
   click(view::ACTIVATE, 0);
   assert_eq!(live_name(), None);
   assert_eq!(desk().notice(), Some("The application ID is missing"));
   // Games have their own one.
   click(view::OPEN_GAME, game("Rust"));
   click(view::ACTIVATE, 0);
   assert!(live_name().is_some());
}

#[test]
fn voice_channels_show_the_game() {
   // Discord takes the name and the icon from the application there.
   for game in GAMES {
      let mut activity = game.activity();
      assert!(is_app_id(&activity.app().unwrap()), "{}", game.title);
      let app = activity.app();
      medal::add(&mut activity);
      assert_eq!(activity.app(), app);
   }
   let mut own = Activity {
      name: "roblox".to_owned(),
      ..Activity::default()
   };
   assert_eq!(own.app().as_deref(), Some("363445589247131668"));
   // Only your own application has this picture.
   own.large = "my_logo".to_owned();
   assert_eq!(own.app(), None);
}

#[test]
fn modes_change_without_a_new_timer() {
   let _fresh = Fresh::new();
   click(view::OPEN_GAME, game("Roblox"));
   let modes = desk().draft.modes();
   let live = || desk().live.as_ref().map(|live| (live.activity.details.clone(), live.start.since));
   let details = || desk().draft.details.clone();
   click(view::MODE, 1);
   assert_eq!((details().as_str(), live()), (modes[0], None));
   click(view::ACTIVATE, 0);
   desk().live.as_mut().unwrap().start.since = 5;
   // Nothing happens by itself.
   assert_eq!(desk().next_at, None);
   click(view::MODE, 2);
   assert_eq!(live(), Some((modes[1].to_owned(), 5)));
   assert!(desk().is_draft_live());
   click(view::MODE, 0);
   assert_eq!(live(), Some((String::new(), 5)));
   click(view::MODE, 99);
   assert_eq!(live(), Some((String::new(), 5)));

   // Something else can be written there, with the same timer.
   click(view::FIELD, Input::Details.index() as u64);
   assert_eq!(desk().typing, Some(Input::Details));
   desk().draft.details = "Pet Simulator 99".to_owned();
   click(view::ACTIVATE, 0);
   assert_eq!(live(), Some(("Pet Simulator 99".to_owned(), 5)));
   // Medal has its own texts, until there is a mode again.
   click(view::MEDAL, 1);
   click(view::FIELD, Input::Details.index() as u64);
   assert_eq!(desk().typing, None);
   click(view::ACTIVATE, 0);
   assert_eq!(live(), Some(("Clipping Roblox".to_owned(), 5)));
   click(view::MODE, 3);
   assert_eq!(live(), Some((modes[2].to_owned(), 5)));
   assert_eq!(live_name().as_deref(), Some("ROBLOX"));

   // In your own preset as well.
   click(view::SAVE, 0);
   click(view::ACTIVATE, 0);
   desk().live.as_mut().unwrap().start.since = 7;
   click(view::MODE, 1);
   assert_eq!(live(), Some((modes[0].to_owned(), 7)));
   click(view::OPEN_GAME, game("Rust"));
   click(view::MODE, 1);
   assert_eq!((details().as_str(), live()), ("", Some((modes[0].to_owned(), 7))));
}

#[test]
fn sends_how_many_play_together() {
   // Others would send something in between.
   let _fresh = Fresh::new();
   let party = |size| {
      let activity = Activity { name: "Chess".to_owned(), party: size, ..Activity::default() };
      let sent = activity.snapshot(APP_ID, 5);
      assert!(crate::wasm_bridge::show_better_rpc(Some(&sent), activity.shown_party()));
      let json = crate::wasm_bridge::better_rpc_sent(&sent);
      crate::wasm_bridge::show_better_rpc(None, None);
      json["party"]["size"].clone()
   };
   assert_eq!(party(Some([2, 5])), serde_json::json!([2, 5]));
   assert!(party(None).is_null());
}

#[test]
fn saves_own_presets() {
   let _fresh = Fresh::new();
   click(view::OPEN_GAME, game("Counter-Strike 2"));
   desk().draft.title = "CS with friends".to_owned();
   desk().draft.kind = Kind::Competing;
   click(view::SAVE, 0);
   assert_eq!(desk().opened, Source::Own(1));
   assert!(!desk().is_changed());
   // The game itself stays the same.
   assert_eq!(GAMES[game("Counter-Strike 2") as usize].activity().title, "Counter-Strike 2");

   // The next changes go into the same preset.
   desk().draft.state = "Inferno".to_owned();
   assert!(desk().is_changed());
   click(view::SAVE, 0);
   click(view::ACTIVATE, 0);
   click(view::NEW, 0);
   desk().draft.name = "Second one".to_owned();
   click(view::SAVE, 0);

   // After a restart everything is there again, and the timer starts from then.
   let (own, live) = {
      let desk = desk();
      saved::from_json(&saved::to_json(&desk.own, desk.live.as_ref()), 77)
   };
   assert_eq!(own, desk().own);
   assert_eq!(own.iter().map(|own| (own.id, own.activity.title.as_str())).collect::<Vec<_>>(), [(1, "CS with friends"), (2, "Second one")]);
   assert_eq!((own[0].activity.state.as_str(), own[0].activity.kind), ("Inferno", Kind::Competing));
   let live = live.unwrap();
   assert_eq!((live.source, live.start.since, live.activity.state.as_str()), (Source::Own(1), 77, "Inferno"));

   // Only the second click deletes it.
   click(view::OPEN_OWN, 1);
   click(view::DELETE, 0);
   click(view::TIMER, 1);
   click(view::DELETE, 0);
   assert_eq!(desk().own.len(), 2);
   click(view::DELETE, 0);
   assert_eq!(desk().own.len(), 1);
   assert!(desk().live.is_some());
}

#[test]
fn every_game_can_have_medal() {
   let _fresh = Fresh::new();
   for index in 0..GAMES.len() {
      let original = GAMES[index].activity();
      let mut activity = original.clone();
      medal::add(&mut activity);
      assert_eq!(activity.problems(), [], "{}", original.title);
      // Twice is the same as once.
      let once = activity.clone();
      medal::add(&mut activity);
      assert_eq!(activity, once);
      medal::remove(&mut activity);
      assert_eq!(activity, original);
   }

   click(view::OPEN_GAME, game("Minecraft"));
   desk().draft.details = "Survival".to_owned();
   desk().draft.state = "My world".to_owned();
   click(view::MEDAL, 1);
   let texts = || {
      let Activity { name, details, state, .. } = desk().draft.clone();
      [name, details, state]
   };
   assert_eq!(texts(), ["Minecraft with Medal", "Clipping Minecraft", "with Medal"]);
   // It's still there after a restart, and what was there before as well.
   click(view::SAVE, 0);
   click(view::ACTIVATE, 0);
   let (own, live) = {
      let desk = desk();
      saved::from_json(&saved::to_json(&desk.own, desk.live.as_ref()), 1)
   };
   assert_eq!(own, desk().own);
   assert!(medal::is_on(&live.unwrap().activity));
   desk().draft.large_text = "Steve".to_owned();
   click(view::MEDAL, 0);
   assert_eq!(texts(), ["Minecraft", "Survival", "My world"]);
   let draft = desk().draft.clone();
   assert_eq!((draft.small.as_str(), draft.large_text.as_str()), ("", "Steve"));
   assert!(!desk().is_draft_live());

   // There has to be a game first.
   click(view::NEW, 0);
   click(view::MEDAL, 1);
   assert!(!medal::is_on(&desk().draft));
}

#[test]
fn broken_files_dont_matter() {
   let json = serde_json::json!({ "presets": [5, { "id": 1, "name": "A" }, { "id": 1, "name": 7 }], "live": "no" });
   let (own, live) = saved::from_json(&json, 0);
   assert_eq!(own.iter().map(|own| (own.id, own.activity.name.as_str())).collect::<Vec<_>>(), [(1, "A"), (2, "")]);
   assert!(live.is_none());
}

#[test]
fn changes_are_still_there_later() {
   let _fresh = Fresh::new();
   click(view::OPEN_GAME, 2);
   desk().draft.state = "Nuke".to_owned();
   click(view::OPEN_GAME, 3);
   assert_ne!(desk().draft.state, "Nuke");
   click(view::OPEN_GAME, 2);
   assert_eq!(desk().draft.state, "Nuke");
   click(view::RESET, 0);
   assert!(!desk().is_changed());
}

#[test]
fn games_stay_like_the_real_ones() {
   let _fresh = Fresh::new();
   for index in [game("Roblox"), game("PUBG"), game("Rust")] {
      click(view::OPEN_GAME, index);
      let original = desk().draft.clone();
      for (input, number) in Input::ALL.into_iter().zip(0..) {
         click(view::FIELD, number);
         let has_modes = input == Input::Details && !original.modes().is_empty();
         let is_open = has_modes || matches!(input, Input::AppId | Input::Search);
         assert_eq!(desk().typing == Some(input), is_open, "{input:?}");
         if !is_open {
            click(view::CLEAR, number);
         }
      }
      click(view::KIND, 2);
      click(view::TIMER, 0);
      click(view::CHANGE, 3);
      assert_eq!(desk().draft, original);
      // These two are up to you, and go back.
      click(view::MEDAL, 1);
      click(view::MEDAL, 0);
      click(view::CHANGE, 1);
      click(view::CHANGE, 0);
      click(view::CHANGE, original.change().number());
      assert!(original.change() == Change::Never || desk().draft == original);
      click(view::RESET, 0);
      assert_eq!(desk().draft, original);
   }
   // Everything can be changed in a copy.
   click(view::OPEN_GAME, game("PUBG"));
   click(view::SAVE, 0);
   click(view::KIND, 2);
   click(view::FIELD, Input::Name.index() as u64);
   assert_eq!(desk().typing, Some(Input::Name));
   assert_eq!(desk().draft.kind, Kind::Watching);
   click(view::OPEN_GAME, game("PUBG"));
   assert!(!desk().is_changed());
}

#[test]
fn games_are_right_again_after_a_restart() {
   let _fresh = Fresh::new();
   let restart = || {
      let json = {
         let desk = desk();
         saved::to_json(&desk.own, desk.live.as_ref())
      };
      crate::plugins::better_rpc::desk::load(&json);
      let opened = desk().opened;
      (opened, desk().draft.clone())
   };
   click(view::OPEN_GAME, game("PUBG"));
   click(view::MEDAL, 1);
   click(view::ACTIVATE, 0);
   assert_eq!(restart().0, Source::Game(game("PUBG") as usize));
   desk().live.as_mut().unwrap().activity.name = "Something else".to_owned();
   let (opened, draft) = restart();
   assert_eq!((opened, draft.name.as_str()), (Source::Game(game("PUBG") as usize), "PUBG: BATTLEGROUNDS with Medal"));
   assert!(medal::is_on(&draft));
   click(view::MEDAL, 0);
   click(view::CHANGE, 1);
   assert!(!desk().is_changed());

   // The mode is still there.
   click(view::OPEN_GAME, game("Minecraft"));
   click(view::MODE, 1);
   click(view::ACTIVATE, 0);
   let (opened, draft) = restart();
   assert_eq!((opened, draft.details.as_str()), (Source::Game(game("Minecraft") as usize), "Singleplayer"));
}

#[test]
fn sends_everything_to_discord() {
   let _fresh = Fresh::new();
   let mut activity = GAMES[game("Roblox") as usize].activity();
   medal::add(&mut activity);
   let sent = activity.snapshot(APP_ID, 5);
   assert_eq!((sent.app_name.as_str(), sent.activity_type, sent.start_timestamp_ms), ("Roblox with Medal", 0, Some(5)));
   assert_eq!((sent.details.as_deref(), sent.state.as_deref()), (Some("Clipping Roblox"), Some("with Medal")));
   assert_eq!((sent.large_image_text.as_deref(), sent.small_image_text.as_deref()), (None, Some("Medal")));
   assert_eq!(sent.buttons.len(), 2);
   assert!(crate::wasm_bridge::show_better_rpc(Some(&sent), None));
   assert!(crate::wasm_bridge::show_better_rpc(None, None));

   let empty = Activity {
      name: " Chess ".to_owned(),
      details: "  ".to_owned(),
      buttons: [Button::default(), Button { text: "Play".to_owned(), url: "https://a.de".to_owned() }],
      ..Activity::default()
   };
   let sent = empty.snapshot(APP_ID, 5);
   assert_eq!((sent.app_name.as_str(), sent.details, sent.large_image_key, sent.start_timestamp_ms), ("Chess", None, None, None));
   assert_eq!(sent.buttons, [RpcButton { label: "Play".to_owned(), url: "https://a.de".to_owned() }]);
}

#[test]
fn only_loads_real_links() {
   assert_eq!(pictures::get("logo", true), None);
   assert_eq!(pictures::get("https://", true), None);
   assert_eq!(pictures::get("https://example.com/not-there.png", true), Some(pictures::Picture::Loading));
}
