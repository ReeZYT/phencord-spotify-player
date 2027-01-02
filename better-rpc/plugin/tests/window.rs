//! What the window shows, and the keys.

use super::{
   super::{
      activity::{
         Input,
         Kind,
      },
      desk::{
         Source,
         desk,
      },
      games::GAMES,
      texts::{
         german,
         set_german,
      },
      view,
      typing::on_typed,
      window::on_key,
   },
   Fresh,
   click,
};
use crate::{
   native_input::{
      self,
      InputField,
   },
   plugins::{
      api::Ui,
      spotify_player::{
         parts::Part,
         scroll,
      },
   },
};

fn texts(ui: &Ui) -> Vec<String> {
   match ui {
      Ui::Text { text, .. } => vec![text.clone()],
      Ui::SpotifyPart(part) => {
         match &**part {
            Part::Panel(panel) => panel.children.iter().flat_map(texts).collect(),
            _ => Vec::new(),
         }
      },
      _ => Vec::new(),
   }
}

fn shown() -> Vec<String> {
   texts(&view::window().unwrap())
}

#[test]
fn shows_everything() {
   let _fresh = Fresh::new();
   assert!(view::window().is_none());
   click(view::OPEN, 0);
   click(view::OPEN_GAME, 0);
   click(view::MEDAL, 1);
   let texts = shown();
   for text in ["Roblox", "With Medal", "Roblox with Medal", "Clipping Roblox", "with Medal", "0:00", "Follow on Medal", "Minecraft", "Activate", "Only you see this"] {
      assert!(texts.iter().any(|shown| shown == text), "{text} is missing in {texts:?}");
   }
   click(view::MEDAL, 0);
   let texts = shown();
   assert!(["ROBLOX", "Only the game", "Brookhaven RP", "RIVALS"].iter().all(|text| texts.iter().any(|shown| shown == text)), "{texts:?}");
   click(view::MEDAL, 1);
   click(view::ACTIVATE, 0);
   let texts = shown();
   assert!(["Is live", "Turn off", "Live: Roblox with Medal"].iter().all(|text| texts.iter().any(|shown| shown == text)));
}

#[test]
fn searches_presets() {
   let _fresh = Fresh::new();
   click(view::OPEN, 0);
   "counter".clone_into(&mut desk().query);
   assert_eq!(desk().found().1.len(), 1);
   "modern warfare".clone_into(&mut desk().query);
   assert_eq!(desk().found().1.len(), 1);
   "counter".clone_into(&mut desk().query);
   desk().typing = Some(Input::Search);
   on_key(0x0D, false, false);
   assert_eq!(GAMES.iter().position(|game| game.title == "Counter-Strike 2").map(Source::Game), Some(desk().opened));
   "nothing like that".clone_into(&mut desk().query);
   assert!(shown().iter().any(|text| text == "Nothing found"));
}

#[test]
fn tab_goes_through_the_fields() {
   let _fresh = Fresh::new();
   click(view::OPEN, 0);
   click(view::SAVE, 0);
   click(view::FIELD, Input::Title.index() as u64);
   assert_eq!(desk().typing, Some(Input::Title));
   on_key(0x09, false, false);
   assert_eq!(desk().typing, Some(Input::Name));
   on_key(0x09, true, false);
   on_key(0x09, true, false);
   assert_eq!(desk().typing, Some(Input::Search));
   // Letters are for the field, without one nobody gets them.
   assert!(!on_key(0x41, false, false));
   on_key(0x1B, false, false);
   assert_eq!(desk().typing, None);
   assert!(desk().is_open);
   assert!(on_key(0x41, false, false));
   on_key(0x1B, false, false);
   assert!(!desk().is_open);
}

#[test]
fn types_into_the_right_field() {
   let _fresh = Fresh::new();
   click(view::OPEN, 0);
   click(view::OPEN_GAME, 0);
   click(view::SAVE, 0);
   click(view::MEDAL, 1);
   let write = |text: &str| {
      native_input::clear_field_if_focused(InputField::SpotifySearch, text);
      on_typed();
   };
   click(view::FIELD, Input::Title.index() as u64);
   write("Mine");
   click(view::FIELD, Input::Name.index() as u64);
   on_typed();
   assert_eq!(desk().draft.name, "Roblox with Medal");
   write("Roblox\nagain");
   assert_eq!(desk().draft.name, "Roblox again");
   assert_eq!(desk().draft.title, "Mine");
   // What was typed after that isn't for us.
   click(view::TIMER, 0);
   write("nobody");
   assert_eq!(desk().draft.name, "Roblox again");
   assert!(!native_input::is_focused(InputField::SpotifySearch));
}

#[test]
fn clears_a_field() {
   let _fresh = Fresh::new();
   click(view::OPEN_GAME, 0);
   click(view::SAVE, 0);
   click(view::MEDAL, 1);
   click(view::CLEAR, Input::Details.index() as u64);
   assert_eq!(desk().draft.details, "");
   assert_eq!(desk().draft.state, "with Medal");
}

#[test]
fn has_its_own_scrollbars() {
   let key = |area: usize| 50 + area as u32;
   assert_eq!(view::scrollbar_of(key(scroll::RPC_FIELDS)), Some(scroll::RPC_FIELDS));
   assert_eq!(view::scrollbar_of(key(scroll::BOARD_LISTS)), None);
   assert_eq!(view::scrollbar_of(view::OPEN), None);
}

#[test]
fn every_text_is_also_german() {
   let view = concat!(
      include_str!("../view/bar.rs"),
      include_str!("../view/change.rs"),
      include_str!("../view/fields.rs"),
      include_str!("../view/mod.rs"),
      include_str!("../view/plan.rs"),
      include_str!("../view/presets.rs"),
      include_str!("../view/preview.rs"),
      include_str!("../activity.rs"),
      include_str!("../changes.rs"),
      include_str!("../moments.rs"),
      include_str!("../cards.rs"),
      include_str!("../people.rs"),
      include_str!("../settings.rs"),
   );
   let code = view.lines().filter(|line| !line.trim_start().starts_with("//") && !line.contains("log::"));
   let texts: Vec<_> = code.flat_map(|line| line.split('"').skip(1).step_by(2)).collect();
   let missing: Vec<_> = texts.iter().filter(|text| text.contains(' ') && german(text).is_none()).collect();
   assert!(missing.iter().all(|text| ["Better CustomRPC", "it has none"].contains(text)), "{missing:?}");
   assert!(Kind::ALL.iter().all(|kind| german(kind.name()).is_some()));
}

#[test]
fn everything_fits_into_the_window() {
   let _fresh = Fresh::new();
   click(view::OPEN, 0);
   click(view::OPEN_GAME, 0);
   click(view::MEDAL, 1);
   click(view::SAVE, 0);
   click(view::ACTIVATE, 0);
   desk().has_old = true;
   for is_german in [false, true] {
      set_german(is_german);
      for (is_deleting, change) in [(false, 0), (true, 0), (false, 1), (false, 3)] {
         click(view::CHANGE, change);
         desk().is_deleting = is_deleting;
         let cut: Vec<_> = shown().into_iter().filter(|text| text.contains('…')).collect();
         // Only the links.
         assert!(cut.iter().all(|text| text.starts_with("http") ), "{cut:?}");
      }
   }
   // The longest texts of a game with matches.
   click(view::OPEN_GAME, GAMES.iter().position(|game| game.title == "VALORANT").unwrap() as u64);
   click(view::MATCHES, 12);
   click(view::ACTIVATE, 0);
   click(view::LAST_MATCH, 0);
   for _ in 0..2 {
      click(view::LAST_MATCH, 0);
      for is_german in [false, true] {
         set_german(is_german);
         assert!(shown().iter().all(|text| !text.contains('…') || text.starts_with("http")));
      }
   }
   while !desk().shown().0.is_over {
      click(view::SKIP, 0);
   }
   assert!(shown().iter().all(|text| !text.contains('…') || text.starts_with("http")) && shown().iter().any(|text| text == "Nochmal"));
}
