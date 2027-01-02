//! Better CustomRPC: shows others what you play, with presets for games.
//!
//! - `activity` is what others can see, and what Discord allows in it
//! - `games` are the presets that are always there
//! - `moments` makes both lines change by themselves, `matches` is how the games do that, and
//!   `clock` sends it
//! - `medal` is the tick that makes every game look like it's recorded with Medal
//! - `desk` is what the window shows: the presets, the one that is open, and the live one
//! - `changes` is what you can do with them
//! - `saved` are your own presets in Phencord's file for us
//! - `pictures` loads the pictures for the preview
//! - `people` knows what others play, `copied` makes a preset of it, and `cards` puts "save as
//!   preset" into the menu of an activity
//! - `settings` are the ones of the plugin, the window shows them as well
//! - `typing` are the text fields, `window` opens and closes, `view` is how it looks
//! - `texts` has the German ones
//!
//! Nothing that you change in the window is sent anywhere until you click on activate.

mod activity;
mod cards;
mod changes;
mod clock;
mod copied;
mod desk;
mod games;
mod matches;
mod medal;
mod moments;
mod people;
#[cfg_attr(test, allow(dead_code))] mod pictures;
mod plan;
mod saved;
mod settings;
#[cfg(test)] mod tests;
mod texts;
mod typing;
mod view;
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))] mod window;

use std::sync::atomic::{
   AtomicBool,
   Ordering,
};

pub(crate) use desk::is_open as has_window;
#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use settings::{
   hint,
   open as open_settings,
};
#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use cards::{
   MENU as CARD_MENU,
   is_card_menu,
};
#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use typing::{
   on_typed,
   stopped_typing,
};
pub(crate) use view::window as draw_window;
#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use window::{
   close as give_up,
   on_key,
};

use serde_json::Value;

use self::{
   activity::{
      Input,
      Kind,
   },
   settings::use_settings,
};
use super::{
   api::{
      HookCaps,
      NativePlugin,
      PluginContext,
      PluginSpec,
      SettingDef,
      SettingKind,
      UiAction,
      UiNode,
      UiTarget,
      UiText,
   },
   spotify_player::{
      scroll,
      speaks_german,
   },
};
use crate::ui_tap::take_pressed;

const APP_ID: &str = "appID";
const ABOVE_CHAT: &str = "aboveChat";

pub const SPEC: PluginSpec = PluginSpec {
   id:               "betterCustomRPC",
   name:             "BetterCustomRPC",
   description:      "Shows others what you play. With presets for games, your own presets, and a preview that only you see",
   authors:          &["ReeZ"],
   tags:             &["Activity", "Customisation"],
   required:         false,
   hidden:           false,
   requires_restart: false,
   default_enabled:  false,
   dependencies:     &[],
   capabilities:     HookCaps(HookCaps::UI.0 | HookCaps::LOCAL_STORE.0 | HookCaps::GATEWAY.0),
   settings:         &[
      SettingDef {
         key:              APP_ID,
         label:            "Application ID",
         description:      "From discord.com/developers/applications. If this is empty, it uses the one of CustomRPC",
         kind:             SettingKind::String { default: "", placeholder: "123456789012345678" },
         requires_restart: false,
      },
      SettingDef {
         key:              ABOVE_CHAT,
         label:            "Button above the chat",
         description:      "Puts the button into the bar above the chat, in case there isn't enough room next to your name",
         kind:             SettingKind::Bool { default: false },
         requires_restart: false,
      },
   ],
};

const SETTINGS_BUTTON: UiTarget = UiTarget::IdOrAutomation("user-panel-settings");
/// The buttons next to your name.
const PANEL: UiTarget = UiTarget::ParentOf(&SETTINGS_BUTTON);
/// The bar above the chat, also in case the buttons can't be found.
const HEADER: UiTarget = UiTarget::IdOrAutomation("channel-header");

/// The dots on what somebody does, in their profile.
const DOTS: UiTarget = UiTarget::IdOrAutomationPrefix(cards::DOTS);
/// The same for what somebody has done before.
const OLD_DOTS: UiTarget = UiTarget::IdOrAutomationPrefix(cards::OLD_DOTS);
/// Everything, because nothing in a profile has a name that stays. `cards` only reads it while
/// there is an activity.
const ANYTHING: UiTarget = UiTarget::IdPrefix("");
/// Says whose profile it is.
const USERNAME: UiTarget = UiTarget::IdOrAutomationPrefix(people::USERNAME);

/// Whether the button is next to your name.
static IS_IN_PANEL: AtomicBool = AtomicBool::new(false);

pub struct BetterRpc;

impl NativePlugin for BetterRpc {
   fn spec(&self) -> &'static PluginSpec {
      &SPEC
   }

   fn on_enable(&self, ctx: &PluginContext<'_>) {
      texts::set_german(speaks_german());
      use_settings(ctx);
      desk::load(&ctx.load_store());
      changes::publish();
      cards::add_to_menus();
      // The button should be there right away.
      redraw();
   }

   fn on_disable(&self, _ctx: &PluginContext<'_>) {
      window::close();
      changes::hide();
      cards::leave_menus();
      people::forget();
      IS_IN_PANEL.store(false, Ordering::Relaxed);
   }

   fn on_settings_changed(&self, ctx: &PluginContext<'_>) {
      if use_settings(ctx) {
         changes::publish();
      }
      redraw();
   }

   fn on_gateway_event(&self, event: &str, data: &Value, _ctx: &PluginContext<'_>) {
      people::listen(event, data);
   }

   fn ui_targets(&self) -> &'static [UiTarget] {
      &[PANEL, HEADER, DOTS, OLD_DOTS, USERNAME]
   }

   fn on_ui(&self, node: &mut UiNode<'_>, ctx: &PluginContext<'_>) {
      match node.target() {
         DOTS | OLD_DOTS => {
            people::drawn(node);
            cards::drawn(node);
            return;
         },
         USERNAME => {
            people::drawn(node);
            return;
         },
         _ => {},
      }
      let is_panel = node.target() == PANEL;
      let is_wanted = if ctx.bool(ABOVE_CHAT) { !is_panel } else { is_panel || !IS_IN_PANEL.load(Ordering::Relaxed) };
      let is_there = is_wanted && node.push(&view::open_button());
      if is_panel {
         IS_IN_PANEL.store(is_there, Ordering::Relaxed);
      }
   }

   fn ui_text_scopes(&self) -> &'static [UiTarget] {
      &[ANYTHING]
   }

   fn on_ui_text(&self, text: &mut UiText<'_>, _ctx: &PluginContext<'_>) {
      cards::read(text);
   }

   fn on_ui_action(&self, action: UiAction, ctx: &PluginContext<'_>) {
      if action.key == view::DOTS {
         cards::opened(action.arg);
         return;
      }
      // Nothing opens next to our buttons, but the next click would get the place otherwise.
      let _ = take_pressed();
      if !matches!(action.key, view::FIELD | view::CLEAR) {
         typing::leave();
      }
      if action.key != view::DELETE {
         desk::desk().is_deleting = false;
      }
      let index = action.arg as usize;
      match action.key {
         view::OPEN => {
            texts::set_german(speaks_german());
            use_settings(ctx);
            window::toggle();
         },
         view::CLOSE => window::close(),
         view::OPEN_GAME => changes::open(desk::Source::Game(index)),
         view::OPEN_OWN => changes::open(desk::Source::Own(action.arg)),
         view::NEW => changes::open_new(),
         view::FIELD => typing::focus(Input::ALL.get(index).copied()),
         view::CLEAR => typing::clear(Input::ALL.get(index).copied()),
         view::KIND => changes::set_kind(Kind::ALL.get(index).copied()),
         view::ABOVE_CHAT => settings::put_above_chat(action.arg == 1),
         view::MEDAL => changes::set_medal(action.arg == 1),
         view::MODE => changes::set_mode(index),
         view::CHANGE => changes::set_change(action.arg),
         view::MATCHES => plan::set_matches(action.arg),
         view::PEOPLE => plan::set_people(action.arg),
         view::AFTER => plan::set_off(action.arg == 1),
         view::AGAIN => plan::again(),
         view::LAST_MATCH => plan::end_after_match(),
         view::SKIP => desk::desk().skip(),
         view::TIMER => changes::set_timer(action.arg == 1),
         view::ACTIVATE => changes::activate(),
         view::STOP => changes::stop(),
         view::SAVE => changes::save_preset(),
         view::RESET => changes::reset(),
         view::DELETE => changes::delete(),
         key => {
            if let Some(area) = view::scrollbar_of(key) {
               scroll::on_bar(area, action.arg);
            }
         },
      }
      redraw();
   }
}

fn redraw() {
   crate::ui_tap::request_refresh();
}
