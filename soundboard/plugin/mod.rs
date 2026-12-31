//! Soundboard: plays your own sounds into your microphone.
//!
//! Discord's own soundboard can be muted by others. This one is part of your voice, so
//! it needs no virtual audio cable, and Krisp doesn't hear it.
//!
//! - `media` keeps the mixer in Discord's voice program, see `soundboard/mixer`
//! - `inject` finds that program and loads the mixer there
//! - `shared` is the memory between the two, `hook.sh` copies it from there
//! - `files` is the folder with your sounds, `decode` reads them, `player` plays them
//! - `mix` adds up all sounds that play at once
//! - `speakers` lets you hear them as well
//! - `board` is what the window shows, `saved` what you chose for your sounds
//! - `changes` is what you can do with sounds and folders
//! - `keys` are the shortcuts, `typing` the text fields
//! - `window` opens and closes, `view` is how it looks
//! - `texts` has the German ones, `dialogs` are windows of Windows itself

mod board;
mod changes;
mod decode;
#[cfg(all(target_os = "windows", not(test)))]
#[allow(unsafe_code)]
mod dialogs;
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))] mod files;
#[cfg(all(target_os = "windows", not(test)))]
#[allow(unsafe_code)]
mod inject;
#[cfg(all(target_os = "windows", not(test)))]
#[allow(unsafe_code)]
mod media;
#[cfg(not(all(target_os = "windows", not(test))))]
#[path = "media_stub.rs"]
mod media;
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))] mod keys;
mod mix;
mod player;
mod saved;
#[allow(dead_code)] mod shared;
#[cfg(all(target_os = "windows", not(test)))] mod speakers;
mod status;
#[cfg(test)] mod tests;
mod texts;
mod typing;
mod view;
mod window;
#[cfg(all(target_os = "windows", not(test)))]
#[allow(unsafe_code)]
mod windows;

use std::{
   hash::{
      BuildHasher as _,
      RandomState,
   },
   sync::atomic::{
      AtomicBool,
      Ordering,
   },
};

pub(crate) use board::is_open as has_window;
#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use keys::{
   is_recording,
   on_hotkey,
   on_key,
   on_recorded,
   on_taken,
};
#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use typing::{
   leave_name,
   on_typed,
};
pub(crate) use view::window as draw_window;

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
   },
   spotify_player::{
      beside,
      scroll,
      shortcuts::Keys,
      speaks_german,
   },
};
use crate::ui_tap::take_pressed;

const SHORTCUTS: &str = "shortcuts";
const ONLY_ONE: &str = "onlyOne";
const SAME_LOUDNESS: &str = "sameLoudness";

pub const SPEC: PluginSpec = PluginSpec {
   id:               "soundboard",
   name:             "Soundboard",
   description:      "Plays your own sounds into your microphone, without a virtual audio cable. Please don't abuse it",
   authors:          &["ReeZ"],
   tags:             &["Voice", "Media"],
   required:         false,
   hidden:           false,
   requires_restart: false,
   default_enabled:  false,
   dependencies:     &[],
   capabilities:     HookCaps(HookCaps::UI.0 | HookCaps::LOCAL_STORE.0),
   settings:         &[
      SettingDef {
         key:              SHORTCUTS,
         label:            "Shortcuts",
         description:      "The keys that you chose for your sounds. Also Ctrl + Alt + 1 to 9 on the number pad for the first nine favorites, and 0 to stop everything. They work while a game is in front",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              ONLY_ONE,
         label:            "One sound at a time",
         description:      "A new sound stops the last one instead of playing along with it. Without this, the same sound can even play several times at once",
         kind:             SettingKind::Bool { default: false },
         requires_restart: false,
      },
      SettingDef {
         key:              SAME_LOUDNESS,
         label:            "Equally loud",
         description:      "Makes quiet sounds louder and loud ones quieter. Your own volume of a sound still counts",
         kind:             SettingKind::Bool { default: false },
         requires_restart: false,
      },
   ],
};

const SETTINGS_BUTTON: UiTarget = UiTarget::IdOrAutomation("user-panel-settings");
/// The buttons next to your name.
const PANEL: UiTarget = UiTarget::ParentOf(&SETTINGS_BUTTON);
/// The bar above the chat, in case the buttons can't be found.
const HEADER: UiTarget = UiTarget::IdOrAutomation("channel-header");

/// Whether the button is next to your name.
static IS_IN_PANEL: AtomicBool = AtomicBool::new(false);

pub struct Soundboard;

impl NativePlugin for Soundboard {
   fn spec(&self) -> &'static PluginSpec {
      &SPEC
   }

   fn on_enable(&self, ctx: &PluginContext<'_>) {
      texts::set_german(speaks_german());
      board::load(&ctx.load_store());
      media::set_wanted(true);
      use_settings(ctx);
   }

   fn on_disable(&self, _ctx: &PluginContext<'_>) {
      window::close();
      keys::set_wanted(false);
      player::stop_all();
      media::set_wanted(false);
      IS_IN_PANEL.store(false, Ordering::Relaxed);
   }

   fn on_settings_changed(&self, ctx: &PluginContext<'_>) {
      use_settings(ctx);
   }

   fn ui_targets(&self) -> &'static [UiTarget] {
      &[PANEL, HEADER]
   }

   fn on_ui(&self, node: &mut UiNode<'_>, _ctx: &PluginContext<'_>) {
      if node.target() == PANEL {
         let is_there = node.push(&view::open_button());
         IS_IN_PANEL.store(is_there, Ordering::Relaxed);
      } else if !IS_IN_PANEL.load(Ordering::Relaxed) {
         node.push(&view::open_button());
      }
   }

   fn on_ui_action(&self, action: UiAction, _ctx: &PluginContext<'_>) {
      // Only for the menus, but the next click would get it otherwise.
      let place = take_pressed();
      if !matches!(action.key, view::NAME | view::FOCUS) {
         typing::leave_name();
      }
      let index = action.arg as usize;
      match action.key {
         view::OPEN => {
            texts::set_german(speaks_german());
            window::toggle();
         },
         view::CLOSE => window::close(),
         view::PLAY => play(index, false),
         view::STOP_SOUND => {
            if let Some(sound) = board::at(index) {
               player::stop(&sound.id);
            }
         },
         view::PLAY_SECRETLY => {
            if let Some(id) = changes::take_sound() {
               player::play(&id, true);
            }
         },
         view::RANDOM => play_random(),
         view::STOP => player::stop_all(),
         view::SEEK => player::seek(action.arg),
         view::LISTEN => changes::toggle_listening(),
         view::OWN_VOLUME => changes::set_own_volume(action.arg),
         view::VOLUME_CHOSEN => {
            board::board().dragged = None;
            board::save();
         },
         view::OPEN_LIST => changes::open_list(index),
         view::FAVORITE => changes::toggle_favorite(index),
         view::SOUND_MENU => changes::open_sound(index, beside(place, view::menu_height(view::SOUND_CHOICES))),
         view::FOLDER_MENU => changes::open_folder(index, beside(place, view::menu_height(view::FOLDER_CHOICES))),
         view::CLOSE_MENU => changes::close_popup(),
         view::CHOOSE_FOLDER => changes::go_on(board::Popup::Move),
         view::CHOOSE_KEYS => changes::go_on(|id| board::Popup::Keys(id, None)),
         view::REMOVE_KEYS => keys::on_recorded(DELETE_KEY),
         view::MOVE_TO => changes::choose_folder(index),
         view::RENAME => changes::rename(),
         view::RENAME_OPENED => changes::rename_opened(),
         view::DELETE => changes::delete(),
         view::NEW_FOLDER => changes::new_folder(),
         view::ADD => changes::add_sounds(),
         view::EXPLORER => changes::show_in_explorer(),
         view::FOCUS => typing::search(),
         view::CLEAR => typing::clear(),
         // The text field that is there already.
         view::NAME => {},
         key => {
            if let Some(area) = view::scrollbar_of(key) {
               scroll::on_bar(area, action.arg);
            } else if let Some(index) = view::slider_of(key) {
               board::set_volume(index, action.arg);
            }
         },
      }
      redraw();
   }
}

/// As if somebody had pressed Delete to have no shortcut for a sound.
const DELETE_KEY: Keys = Keys { held: 0, key: 0x2E };

fn play(index: usize, is_secret: bool) {
   if let Some(sound) = board::at(index) {
      player::play(&sound.id, is_secret);
   }
}

/// One of the sounds that are shown, but not the same twice in a row.
fn play_random() {
   let last = player::now().map(|now| now.id);
   let choices: Vec<_> = {
      let board = board::board();
      let shown = board.shown();
      let others: Vec<_> = shown.iter().copied().filter(|index| Some(&board.files.sounds[*index]) != last.as_ref()).collect();
      if others.is_empty() { shown } else { others }
   };
   // Every hasher of the standard library starts with other random numbers.
   let random = RandomState::new().hash_one(0) as usize;
   if let Some(index) = random.checked_rem(choices.len()).map(|index| choices[index]) {
      play(index, false);
   }
}

fn use_settings(ctx: &PluginContext<'_>) {
   player::ONLY_ONE.store(ctx.bool(ONLY_ONE), Ordering::Relaxed);
   player::SAME_LOUDNESS.store(ctx.bool(SAME_LOUDNESS), Ordering::Relaxed);
   keys::set_wanted(ctx.bool(SHORTCUTS));
}

fn redraw() {
   crate::ui_tap::request_refresh();
}

/// The window can't be drawn, so it must not stay open.
pub(crate) fn give_up() {
   window::close();
}
