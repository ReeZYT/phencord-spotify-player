//! The plugin as Phencord calls it.

use phencord_common::PhencordConfig;
use serde_json::json;

use super::{
   super::{
      HIDE_WHEN_PAUSED,
      SPEC,
      SpotifyPlayer,
      USER_PANEL,
      source,
      state::NowPlaying,
      view,
      worker,
   },
   lock,
   paused,
   playing,
   song,
   view::{
      click_keys,
      texts,
   },
};
use crate::{
   plugins::api::{
      NativePlugin as _,
      PluginContext,
      Ui,
      UiAction,
      UiTarget,
   },
   ui_tap::{
      TestNodeSpec,
      TestPathEntry,
      with_test_ui_node,
   },
};

/// What the plugin adds to a panel with two children, and at which index.
fn drawn(config: &PhencordConfig) -> Vec<(usize, Ui)> {
   let panel = TestNodeSpec {
      target:         UiTarget::Id(USER_PANEL),
      id_name:        Some(USER_PANEL),
      id_number:      None,
      label:          None,
      background_rgb: None,
      own_path:       &[
         TestPathEntry::View(0x0001_0000_0009),
         TestPathEntry::Name(USER_PANEL),
      ],
      around_path:    &[],
      child_count:    2,
   };
   with_test_ui_node(&panel, |node| {
      SpotifyPlayer.on_ui(node, &PluginContext::new(&SPEC, config));
   })
   .pushed_ui
}

#[test]
fn draws_a_spacer_first_and_the_player_last() {
   let _lock = lock();
   let config = PhencordConfig::default();
   worker::set(None);
   assert!(drawn(&config).is_empty());

   worker::set(Some(playing(song())));
   let ui = drawn(&config);
   let [(0, spacer), (3, player)] = &ui[..] else {
      panic!("wrong order: {ui:?}");
   };
   assert!(texts(spacer).is_empty() && click_keys(spacer).is_empty());
   assert_eq!(texts(player)[0], "Late Train Home");
   worker::set(None);
}

#[test]
fn can_hide_while_paused() {
   let _lock = lock();
   let mut config = PhencordConfig::default();
   worker::set(Some(playing(paused())));
   assert_eq!(drawn(&config).len(), 2);

   config
      .plugin_settings
      .entry(SPEC.id.to_owned())
      .or_default()
      .insert(HIDE_WHEN_PAUSED.to_owned(), json!(true));
   assert!(drawn(&config).is_empty());

   worker::set(Some(playing(song())));
   assert_eq!(drawn(&config).len(), 2);
   worker::set(None);
}

#[test]
fn clicks_show_up_right_away() {
   let _lock = lock();
   let config = PhencordConfig::default();
   let ctx = PluginContext::new(&SPEC, &config);
   let click = |key, arg| SpotifyPlayer.on_ui_action(UiAction::new(key, arg), &ctx);

   worker::set(Some(NowPlaying::update(None, song(), source::now_ms())));
   click(view::TOGGLE, 0);
   click(view::SHUFFLE, 0);
   click(view::SEEK, 0);
   click(view::VOLUME, 20);
   let now = worker::current().expect("the song is still there");
   assert!(!now.song().is_playing);
   assert_eq!(now.song().shuffle, Some(true));
   assert_eq!(now.song().volume, Some(20));
   assert_eq!(now.position(source::now_ms()), 0);

   // Clicking without a song does nothing.
   worker::set(None);
   click(view::TOGGLE, 0);
   click(view::SEEK, 3);
   assert!(worker::current().is_none());
}
