//! Shared helpers, the other tests are in the files next to this one.

mod decode;
mod sounds;
mod window;

use std::{
   fs,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
};

use phencord_common::PhencordConfig;
use serde_json::json;

use super::{
   HEADER,
   PANEL,
   SPEC,
   Soundboard,
   board::{
      self,
      List,
      board,
   },
   files,
   keys,
   status::{
      self,
      Status,
   },
   texts::set_german,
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

/// A folder with these sounds, it's gone again at the end of the test. The board is global,
/// so the tests with one can't run at the same time.
struct Folder(#[allow(dead_code)] MutexGuard<'static, ()>);

impl Folder {
   fn with(sounds: &[&str]) -> Self {
      static LOCK: Mutex<()> = Mutex::new(());
      let lock = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
      let root = files::sounds_dir(None).unwrap();
      for sound in sounds {
         let path = root.join(sound);
         fs::create_dir_all(path.parent().unwrap()).unwrap();
         fs::write(path, "").unwrap();
      }
      board::load(&json!({}));
      Self(lock)
   }
}

impl Drop for Folder {
   fn drop(&mut self) {
      opened_window::close();
      board().list = List::All;
      set_german(false);
      status::set(Status::NoCall);
      keys::set_wanted(false);
      let _ = fs::remove_dir_all(files::dir().unwrap());
   }
}

fn click(key: u32, arg: u64) {
   let config = PhencordConfig::default();
   Soundboard.on_ui_action(UiAction::new(key, arg), &PluginContext::new(&SPEC, &config));
}

fn sounds() -> Vec<String> {
   board().files.sounds.clone()
}

/// Whether there is a button in this part of Discord.
fn has_button(target: UiTarget) -> bool {
   let config = PhencordConfig::default();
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
   let drawn = with_test_ui_node(&node, |node| Soundboard.on_ui(node, &PluginContext::new(&SPEC, &config)));
   !drawn.pushed_ui.is_empty()
}

#[test]
fn the_button_is_only_there_once() {
   assert!(has_button(HEADER));
   assert!(has_button(PANEL));
   assert!(!has_button(HEADER));
}
