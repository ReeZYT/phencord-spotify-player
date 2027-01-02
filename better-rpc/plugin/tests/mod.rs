//! Shared helpers, the other tests are in the files next to this one.

mod moments;
mod people;
mod plan;
mod presets;
mod window;

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use phencord_common::PhencordConfig;
use serde_json::json;

use super::{
   ABOVE_CHAT,
   BetterRpc,
   HEADER,
   PANEL,
   SPEC,
   activity::Input,
   desk::{
      self,
      desk,
   },
   open_settings,
   texts::set_german,
   view,
   window as opened_window,
};
use crate::{
   plugins::api::{
      NativePlugin as _,
      PluginContext,
      UiAction,
      UiTarget,
   },
   ui_tap::{
      TestNodeSpec,
      with_test_ui_node,
   },
};

const APP_ID: &str = "123456789012345678";

/// The window without own presets. There is only one, so the tests can't run at the same time.
struct Fresh(#[allow(dead_code)] MutexGuard<'static, ()>);

impl Fresh {
   fn new() -> Self {
      static LOCK: Mutex<()> = Mutex::new(());
      let lock = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
      desk::load(&json!({}));
      APP_ID.clone_into(&mut desk().app_id);
      Self(lock)
   }
}

impl Drop for Fresh {
   fn drop(&mut self) {
      opened_window::close();
      set_german(false);
      desk().has_old = false;
   }
}

fn config() -> PhencordConfig {
   let mut config = PhencordConfig::default();
   let settings = config.plugin_settings.entry(SPEC.id.to_owned()).or_default();
   settings.insert(super::APP_ID.to_owned(), json!(APP_ID));
   config
}

fn click(key: u32, arg: u64) {
   BetterRpc.on_ui_action(UiAction::new(key, arg), &PluginContext::new(&SPEC, &config()));
}

/// As if this much time was over, for what is live.
fn wait(seconds: u64) {
   let mut desk = desk();
   let start = &mut desk.live.as_mut().unwrap().start;
   start.since -= seconds * 1000;
   start.began -= seconds * 1000;
   desk.next_at = Some(desk::now());
   drop(desk);
   super::changes::go_on();
}

/// Whether there is a button in this part of Discord.
fn has_button(target: UiTarget, config: &PhencordConfig) -> bool {
   let node = TestNodeSpec {
      target,
      id_name: None,
      id_number: None,
      label: None,
      background_rgb: None,
      own_path: &[],
      around_path: &[],
      child_count: 3,
   };
   let drawn = with_test_ui_node(&node, |node| BetterRpc.on_ui(node, &PluginContext::new(&SPEC, config)));
   !drawn.pushed_ui.is_empty()
}

#[test]
fn the_button_is_only_there_once() {
   let mut config = config();
   assert!(has_button(HEADER, &config));
   assert!(has_button(PANEL, &config));
   assert!(!has_button(HEADER, &config));
   config.plugin_settings.get_mut(SPEC.id).unwrap().insert(ABOVE_CHAT.to_owned(), json!(true));
   assert!(!has_button(PANEL, &config));
   assert!(has_button(HEADER, &config));
}

#[test]
fn takes_the_application_of_the_old_plugin() {
   let _fresh = Fresh::new();
   let mut config = PhencordConfig::default();
   config.plugins.insert("customRPC".to_owned(), true);
   config.plugin_settings.entry("customRPC".to_owned()).or_default().insert("appID".to_owned(), json!("876543210987654321"));
   assert!(super::use_settings(&PluginContext::new(&SPEC, &config)));
   let known = || {
      let desk = desk();
      (desk.app_id.clone(), desk.has_old)
   };
   assert_eq!(known(), ("876543210987654321".to_owned(), true));
   // The field stays empty then, and the one of the plugin is for both.
   assert_eq!(desk().typed_id, "");
   // Its own setting is more important.
   assert!(super::use_settings(&PluginContext::new(&SPEC, &self::config())));
   assert_eq!(known(), (APP_ID.to_owned(), false));
}

#[test]
fn changes_its_settings_in_the_window() {
   let _fresh = Fresh::new();
   super::use_settings(&PluginContext::new(&SPEC, &config()));
   click(view::OPEN, 0);
   click(view::ACTIVATE, 0);
   let type_id = |id: &str| {
      click(view::FIELD, Input::AppId.index() as u64);
      id.clone_into(&mut desk().typed_id);
      // Other settings don't change what somebody is typing.
      super::use_settings(&PluginContext::new(&SPEC, &config()));
      assert_eq!(desk().typed_id, id);
      click(view::FIELD, Input::Title.index() as u64);
      desk().app_id.clone()
   };
   // Others see it as long as the new one is wrong.
   assert_eq!(type_id("12"), APP_ID);
   assert_eq!(type_id(" 876543210987654321 "), "876543210987654321");
   assert_eq!(type_id(""), APP_ID);

   click(view::ABOVE_CHAT, 1);
   assert!(desk().above_chat);
   click(view::ABOVE_CHAT, 0);
   assert!(!desk().above_chat);
}

#[test]
fn only_opens_its_own_settings() {
   let _fresh = Fresh::new();
   assert!(!open_settings("customRPC"));
   // Nothing works in there while the plugin is off.
   assert!(!open_settings(SPEC.id) && !desk().is_open);
   assert!(super::hint("customRPC").is_none() && super::hint(SPEC.id).is_some());
}
