use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use phencord_common::PhencordConfig;

use super::{
   parts::{
      Glyph,
      GlyphButton,
      Part,
   },
   state::{
      Now,
      Place,
      Repeat,
      Report,
   },
   *,
};
use crate::{
   plugins::api::Ui,
   ui_tap::{
      TestNodeSpec,
      TestPathEntry,
      with_test_ui_node,
   },
};

/// There is one song and one mailbox for the whole program.
pub(super) fn alone() -> MutexGuard<'static, ()> {
   static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
   ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

const T: u64 = 1_800_000_000_000;

pub(super) fn song() -> Report {
   Report {
      title:       "Late Train Home".to_owned(),
      artist:      "The Paper Lanterns".to_owned(),
      album:       "Maps of Nowhere".to_owned(),
      cover:       Some("/home/me/phencord/cache/cover-1.png".to_owned()),
      is_playing:  true,
      duration_ms: 222_000,
      place:       Some(Place { ms: 86_000, at: T }),
      shuffle:     Some(false),
      repeat:      Some(Repeat::Off),
      can_seek:    true,
   }
}

fn part(ui: &Ui) -> Option<&Part> {
   match ui {
      Ui::SpotifyPart(part) => Some(part),
      _ => None,
   }
}

fn walk<'a>(ui: &'a Ui, found: &mut Vec<&'a Ui>) {
   found.push(ui);
   if let Some(Part::Panel(panel)) = part(ui) {
      panel.children.iter().for_each(|child| walk(child, found));
   }
}

fn texts(ui: &Ui) -> Vec<&str> {
   let mut all = Vec::new();
   walk(ui, &mut all);
   all.iter()
      .filter_map(|ui| {
         match ui {
            Ui::Text { text, .. } => Some(text.as_str()),
            _ => None,
         }
      })
      .collect()
}

fn keys(ui: &Ui) -> Vec<u32> {
   let mut all = Vec::new();
   walk(ui, &mut all);
   let mut keys: Vec<u32> = all
      .iter()
      .filter_map(|ui| {
         match (part(ui), ui) {
            (Some(Part::GlyphButton(button)), _) => Some(button.action.key),
            (Some(Part::Panel(panel)), _) => panel.press.map(|press| press.key),
            (_, Ui::IconButton { action, .. }) => Some(action.key),
            _ => None,
         }
      })
      .collect();
   keys.dedup();
   keys
}

const OPEN: view::Looks = view::Looks {
   album:  true,
   folded: false,
};

#[test]
fn the_player_shows_the_song_and_all_buttons() {
   let now = Now::follow(None, song(), T);
   let ui = view::player(&now, T, OPEN);
   assert_eq!(texts(&ui), [
      "Late Train Home",
      "The Paper Lanterns",
      "Maps of Nowhere",
      "1:26",
      "3:42"
   ]);
   assert_eq!(keys(&ui), [
      view::OPEN,
      view::FOLD,
      view::SEEK,
      view::SHUFFLE,
      view::PREVIOUS,
      view::TOGGLE,
      view::NEXT,
      view::REPEAT
   ]);
   assert!(texts(&view::player(&now, T + 3_400, OPEN)).contains(&"1:29"));
}

#[test]
fn folded_it_keeps_the_song_and_one_button() {
   let now = Now::follow(None, song(), T);
   let ui = view::player(&now, T, view::Looks {
      folded: true,
      ..OPEN
   });
   assert_eq!(texts(&ui), ["Late Train Home", "The Paper Lanterns"]);
   assert_eq!(keys(&ui), [view::OPEN, view::TOGGLE, view::FOLD]);
}

#[test]
fn what_spotify_does_not_offer_is_not_there() {
   let now = Now::follow(
      None,
      Report {
         shuffle: None,
         repeat: None,
         can_seek: false,
         album: String::new(),
         cover: None,
         ..song()
      },
      T,
   );
   let ui = view::player(&now, T, OPEN);
   assert_eq!(keys(&ui), [
      view::OPEN,
      view::FOLD,
      view::PREVIOUS,
      view::TOGGLE,
      view::NEXT
   ]);
   let endless = Now::follow(
      None,
      Report {
         duration_ms: 0,
         ..song()
      },
      T,
   );
   assert!(!keys(&view::player(&endless, T, OPEN)).contains(&view::SEEK));
}

#[test]
fn the_buttons_say_what_is_on() {
   let glyphs = |now: &Now| {
      let ui = view::player(now, T, OPEN);
      let mut all = Vec::new();
      walk(&ui, &mut all);
      all.iter()
         .filter_map(|ui| {
            match part(ui) {
               Some(Part::GlyphButton(GlyphButton { glyph, color, .. })) => Some((*glyph, *color)),
               _ => None,
            }
         })
         .collect::<Vec<_>>()
   };
   let off = glyphs(&Now::follow(None, song(), T));
   let on = glyphs(&Now::follow(
      None,
      Report {
         shuffle: Some(true),
         repeat: Some(Repeat::One),
         is_playing: false,
         ..song()
      },
      T,
   ));
   assert_eq!((off[0].0, off[2].0, off[4].0), (Glyph::Shuffle, Glyph::Pause, Glyph::Repeat));
   assert_eq!((on[0].0, on[2].0, on[4].0), (Glyph::Shuffle, Glyph::Play, Glyph::RepeatOne));
   assert_ne!(off[0].1, on[0].1);
   assert_eq!(on[0].1, on[4].1);
}

#[test]
fn the_clock_runs_between_two_words_of_spotify() {
   let first = Now::follow(None, song(), T + 2_000);
   assert_eq!(first.position(T + 2_000), 88_000);
   // The same word again changes nothing.
   let second = Now::follow(Some(&first), song(), T + 4_000);
   assert_eq!(second.position(T + 4_000), 90_000);
   // Paused, and Spotify did not say where: it stays where it was.
   let paused = Report {
      is_playing: false,
      ..song()
   };
   let third = Now::follow(Some(&second), paused.clone(), T + 5_000);
   assert_eq!(third.position(T + 60_000), 91_000);
   // A new word counts more.
   let corrected = Report {
      place: Some(Place {
         ms: 91_300,
         at: T + 5_100,
      }),
      ..paused
   };
   let fourth = Now::follow(Some(&third), corrected, T + 6_000);
   assert_eq!(fourth.position(T + 9_000), 91_300);
   assert_eq!(first.position(T + 900_000), 222_000, "never past the end");
}

#[test]
fn a_new_song_starts_at_zero_until_spotify_says_more() {
   let before = Now::follow(None, song(), T);
   let next = Report {
      title: "Second".to_owned(),
      ..song()
   };
   let now = Now::follow(Some(&before), next.clone(), T + 1_000);
   assert_eq!(now.position(T + 1_000), 0);
   assert_eq!(now.position(T + 3_000), 2_000);
   let later = Report {
      place: Some(Place {
         ms: 400,
         at: T + 1_200,
      }),
      ..next
   };
   let now = Now::follow(Some(&now), later, T + 3_000);
   assert_eq!(now.position(T + 3_000), 2_200);
}

#[test]
fn a_click_shows_at_once_and_does_not_jump_back() {
   let mut now = Now::follow(None, song(), T);
   now.seek(10_000, T + 1_000);
   assert_eq!(now.position(T + 2_000), 11_000);
   // Spotify still tells the old place.
   let after = Now::follow(Some(&now), song(), T + 1_300);
   assert_eq!(after.position(T + 2_000), 11_000);

   let mut now = after;
   assert_eq!(now.toggle_shuffle(T + 2_000), Some(true));
   assert_eq!(now.turn_repeat(T + 2_000), Some(Repeat::All));
   now.toggle(T + 2_000);
   let slow = Now::follow(Some(&now), song(), T + 2_300);
   let shown = slow.song();
   assert_eq!(
      (shown.is_playing, shown.shuffle, shown.repeat),
      (false, Some(true), Some(Repeat::All))
   );
   assert_eq!(slow.position(T + 9_000), 11_000);
   // Spotify never did it, so the truth comes back.
   let refused = Now::follow(Some(&slow), song(), T + 4_000);
   assert_eq!(refused.song().shuffle, Some(false));
   assert!(refused.song().is_playing);
}

#[test]
fn only_the_time_makes_no_other_look() {
   let one = Now::follow(None, song(), T);
   let later = Report {
      place: Some(Place {
         ms: 90_000,
         at: T + 4_000,
      }),
      ..song()
   };
   let two = Now::follow(Some(&one), later, T + 4_000);
   assert!(one.looks_like(&two));
   let louder = Report {
      cover: None,
      ..song()
   };
   assert!(!one.looks_like(&Now::follow(Some(&one), louder, T)));
}

#[test]
fn a_press_on_the_bar_leads_to_its_place() {
   assert_eq!(view::place_of(0, 222_000), 0);
   let middle = view::place_of(view::PARTS / 2, 222_000);
   assert!((110_000..114_000).contains(&middle), "{middle}");
   assert!(view::place_of(view::PARTS - 1, 222_000) < 222_000);
}

#[test]
fn times_and_long_titles_fit() {
   assert_eq!(text::time(86_400), "1:26");
   assert_eq!(text::time(222_000), "3:42");
   assert_eq!(text::time(3_723_000), "1:02:03");
   assert_eq!(text::fit("Late Train Home", 16.0, 232.0), "Late Train Home");
   let long = "The Unbearably Long Name of a Song That Does Not End (Remastered 2011)";
   let cut = text::fit(long, 16.0, 232.0);
   assert!(cut.ends_with('…') && cut.chars().count() < 30, "{cut}");
   assert!(long.starts_with(cut.trim_end_matches('…')));
   assert!(text::fit("夜に駆ける夜に駆ける夜に駆ける夜に駆ける", 16.0, 232.0).ends_with('…'));
   assert_eq!(text::fit("", 16.0, 232.0), "");
}

fn drawn(cfg: &PhencordConfig) -> Vec<(usize, Ui)> {
   let spec = TestNodeSpec {
      target:         UiTarget::Id(PANELS),
      id_name:        Some(PANELS),
      id_number:      None,
      label:          None,
      background_rgb: None,
      own_path:       &[TestPathEntry::View(0x0001_0000_0009), TestPathEntry::Name(PANELS)],
      around_path:    &[],
      child_count:    2,
   };
   with_test_ui_node(&spec, |node| {
      SpotifyPlayer.on_ui(node, &PluginContext::new(&SPEC, cfg));
   })
   .pushed_ui
}

#[test]
fn it_stands_first_in_the_panels_and_only_with_a_song() {
   let _alone = alone();
   let mut cfg = PhencordConfig::default();
   worker::set(None);
   assert!(drawn(&cfg).is_empty());

   let paused = Report {
      is_playing: false,
      ..song()
   };
   worker::set(Some(Now::follow(None, paused, T)));
   let shown = drawn(&cfg);
   // Room before the two that Discord has, the player behind them: Discord
   // paints a ground over the first.
   let places: Vec<usize> = shown.iter().map(|(at, _)| *at).collect();
   assert_eq!(places, [0, 3]);
   assert!(texts(&shown[0].1).is_empty() && keys(&shown[0].1).is_empty());
   assert_eq!(texts(&shown[1].1)[0], "Late Train Home");

   cfg.plugin_settings
      .entry(SPEC.id.to_owned())
      .or_default()
      .insert(HIDE_PAUSED.to_owned(), json!(true));
   assert!(drawn(&cfg).is_empty());
   worker::set(Some(Now::follow(None, song(), T)));
   assert_eq!(drawn(&cfg).len(), 2);
   worker::set(None);
}

#[test]
fn a_click_changes_the_player_before_spotify_answers() {
   let _alone = alone();
   let cfg = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &cfg);
   let press = |key, arg| SpotifyPlayer.on_ui_action(UiAction::new(key, arg), &ctx);
   worker::set(Some(Now::follow(None, song(), session::now_ms())));
   press(view::TOGGLE, 0);
   press(view::SHUFFLE, 0);
   press(view::SEEK, 0);
   let now = worker::current().expect("still a song");
   assert!(!now.song().is_playing);
   assert_eq!(now.song().shuffle, Some(true));
   assert_eq!(now.position(session::now_ms()), 0);
   // Without a song there is nothing to change.
   worker::set(None);
   press(view::TOGGLE, 0);
   press(view::SEEK, 3);
   assert!(worker::current().is_none());
}
