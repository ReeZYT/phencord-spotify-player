//! The settings of the plugin. The gear in Phencord's list of plugins opens our window instead
//! of the usual one, so they are in there as well.

use serde_json::{
   Value,
   json,
};

use super::{
   ABOVE_CHAT,
   APP_ID,
   PluginContext,
   SPEC,
   activity::{
      Input,
      is_app_id,
   },
   changes,
   desk::desk,
   redraw,
   texts::{
      say,
      set_german,
   },
   window,
};
use crate::plugins::{
   is_active,
   spotify_player::speaks_german,
};

/// Phencord's own plugin for this, and its setting.
const OLD: &str = "customRPC";
const OLD_APP_ID: &str = "appID";

/// The gear of a plugin was clicked. Returns whether that was ours, Phencord doesn't have to
/// open anything then. Without the plugin nothing in the window would work.
pub(crate) fn open(plugin_id: &str) -> bool {
   let is_ours = plugin_id == SPEC.id && is_active(plugin_id);
   if is_ours {
      set_german(speaks_german());
      window::open();
      redraw();
   }
   is_ours
}

/// What Phencord's window says while the plugin is off.
pub(crate) fn hint(plugin_id: &str) -> Option<&'static str> {
   set_german(speaks_german());
   (plugin_id == SPEC.id).then(|| say("Turn the plugin on first. Then the presets, the fields and the live preview are in here"))
}

/// Returns whether others have to see something else now.
pub(super) fn use_settings(ctx: &PluginContext<'_>) -> bool {
   let own = ctx.str(APP_ID).trim();
   let app_id = if own.is_empty() { ctx.config.plugin_setting_str(OLD, OLD_APP_ID, "").trim() } else { own };
   let mut desk = desk();
   desk.has_old = ctx.config.plugins.get(OLD) == Some(&true);
   desk.above_chat = ctx.bool(ABOVE_CHAT);
   if desk.typing != Some(Input::AppId) {
      own.clone_into(&mut desk.typed_id);
   }
   let has_changed = desk.app_id != app_id;
   app_id.clone_into(&mut desk.app_id);
   has_changed
}

/// Nobody types into the field for the application anymore.
pub(super) fn use_typed_id() {
   let mut desk = desk();
   let typed = desk.typed_id.trim().to_owned();
   // If it's wrong, the field is red and the last one stays.
   if !(typed.is_empty() || is_app_id(&typed)) {
      return;
   }
   let has_changed = !typed.is_empty() && desk.app_id != typed;
   if has_changed {
      desk.app_id.clone_from(&typed);
   }
   drop(desk);
   if has_changed {
      changes::publish();
   }
   // Without one, `use_settings` takes the one of CustomRPC.
   save(APP_ID, json!(typed));
}

pub(super) fn put_above_chat(is_above: bool) {
   desk().above_chat = is_above;
   save(ABOVE_CHAT, json!(is_above));
}

/// Phencord calls `on_settings_changed` after that. It loads everything again, that's nothing
/// for the thread that draws Discord.
fn save(key: &'static str, value: Value) {
   if cfg!(test) {
      return;
   }
   let thread = std::thread::Builder::new()
      .name("phencord-rpc-settings".to_owned())
      .spawn(move || crate::gpui::change_config(|config| config.set_plugin_setting(SPEC.id, key, value)));
   if let Err(e) = thread {
      log::warn!("better rpc: could not save a setting: {e}");
   }
}
