//! SpotifyPlayer: shows the current song above your own name.
//!
//! - `source` gets the song from Spotify, on this PC or on another device
//! - `soloist` plays music without the Spotify app
//! - `worker` does that on its own thread, about once a second
//! - `state` holds the current song and keeps the time running in between
//! - `library` has your playlists and the search, for the big player
//! - `account` is a login of our own, only for changing playlists
//! - `activity` decides whether others see in your status what you listen to
//! - `lyrics` finds the lyrics and knows which line is sung when
//! - `friends` is what your friends in Discord listen to, `together` plays the same
//! - `language` has the German texts, `preferences` is what you chose in the player
//! - `effects` moves the bar of the song with the music
//! - `overlay` is the big player as a window, `fields` are the text fields in it
//! - `focus` decides whether this or the soundboard gets the keys
//! - `keyboard` moves around in the big player, `shortcuts` work everywhere
//! - `hotkeys` asks Windows for them, and for the ones of the soundboard
//! - `scroll` knows how far its lists are scrolled, `dragging` moves songs in them
//! - `resizing` makes its sides wider, `pictures` asks for a new cover of a playlist
//! - `view` is the layout, `parts` and `host` draw what Phencord can't

#[cfg_attr(test, allow(dead_code))] mod account;
#[cfg_attr(test, allow(dead_code))] mod activity;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))] pub(crate) mod cover;
pub(crate) mod caret;
mod dragging;
pub(crate) mod effects;
mod fade;
mod fields;
#[cfg_attr(test, allow(dead_code))] mod files;
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))] mod focus;
mod friends;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))] mod glow;
pub(crate) mod glyphs;
pub(crate) mod hotkeys;
mod keyboard;
mod language;
#[cfg_attr(test, allow(dead_code))] mod library;
#[cfg_attr(test, allow(dead_code))] mod lyrics;
mod marquee;
mod overlay;
mod pages;
mod pictures;
pub(crate) mod parts;
mod popup;
mod preferences;
mod resizing;
pub(crate) mod scroll;
mod settings;
pub(crate) mod shortcuts;
#[cfg_attr(test, allow(dead_code))] mod soloist;
#[cfg_attr(test, allow(dead_code))] mod source;
mod state;
mod suggestions;
#[cfg(test)] mod tests;
pub(crate) mod text;
mod together;
#[cfg_attr(test, allow(dead_code))] mod ticker;
mod view;
mod volume;
pub(crate) use view::kit;
#[cfg_attr(test, allow(dead_code))] mod worker;

use preferences::Sound;
use serde_json::Value;
#[cfg(not(test))] use settings::CLIENT_ID;
use settings::{
   HIDE_WHEN_PAUSED,
   LYRICS,
   LYRICS_ROWS,
   OTHER_DEVICES,
   PLAY_HERE,
   SHOW_ALBUM,
   SOLOIST_KEY,
   VOLUME,
};
pub use settings::SPEC;
use worker::{
   Command,
   Wanted,
};

use super::api::{
   NativePlugin,
   PluginContext,
   PluginSpec,
   UiAction,
   UiNode,
   UiTarget,
};

/// Discord's id for the panel with your name, mute button and so on.
const USER_PANEL: &str = "user-panels";

#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use focus::{
   is_recording,
   knows_lists,
   on_key,
   on_recorded,
   on_shortcut,
   on_side_button,
   on_typed,
   on_wheel,
   takes_keys,
};
#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use overlay::{
   give_up,
   has_window,
   window as big,
};
#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use scroll::{
   on_mouse,
   on_window,
};
pub(crate) use popup::beside;

/// The soundboard has no language of its own.
pub(crate) fn speaks_german() -> bool {
   preferences::language() == language::Language::German
}

pub struct SpotifyPlayer;

impl NativePlugin for SpotifyPlayer {
   fn spec(&self) -> &'static PluginSpec {
      &SPEC
   }

   fn on_enable(&self, ctx: &PluginContext<'_>) {
      preferences::load(&ctx.load_store());
      shortcuts::apply();
      worker::set_wanted(wanted(ctx));
      #[cfg(not(test))]
      {
         worker::start();
         soloist::configure(soloist_key(ctx), preferences::current().sound);
         account::configure(ctx.str(CLIENT_ID));
      }
   }

   fn on_disable(&self, _ctx: &PluginContext<'_>) {
      overlay::give_up();
      activity::stop();
      shortcuts::stop();
      worker::stop();
      library::stop();
      suggestions::turn_off();
      together::stop();
      soloist::configure(None, Sound::default());
      account::stop();
   }

   fn on_settings_changed(&self, ctx: &PluginContext<'_>) {
      worker::set_wanted(wanted(ctx));
      #[cfg(not(test))]
      {
         soloist::configure(soloist_key(ctx), preferences::current().sound);
         account::configure(ctx.str(CLIENT_ID));
      }
      worker::hurry();
   }

   /// Everything that happens in Discord, also when your own status changes.
   fn on_gateway_event(&self, event: &str, data: &Value, _ctx: &PluginContext<'_>) {
      let has_song = source::on_event(event, data);
      if activity::on_event(event) || has_song {
         worker::hurry();
      }
      if friends::on_event(event, data) {
         together::follow();
         library::friends_changed();
      }
   }

   fn ui_targets(&self) -> &'static [UiTarget] {
      &[UiTarget::Id(USER_PANEL)]
   }

   /// Called every time Discord draws the user panel.
   fn on_ui(&self, node: &mut UiNode<'_>, ctx: &PluginContext<'_>) {
      worker::panel_drawn(node.view_id());
      let Some(now) = worker::current() else {
         return;
      };
      if ctx.bool(HIDE_WHEN_PAUSED) && !now.song().is_playing {
         return;
      }
      let looks = view::Looks {
         album:       ctx.bool(SHOW_ALBUM),
         folded:      preferences::current().is_folded,
         lyrics_rows: ctx.usize(LYRICS_ROWS),
         volume_open: volume::is_open(),
         big:         false,
         bar:         preferences::current().bar,
         activity:    activity::is_shown(),
         saved:       library::saved(now.song()),
      };
      if node.insert(0, &view::spacer(&now, looks)) {
         node.push(&view::pinned(&now, source::now_ms(), looks));
      }
   }

   fn on_ui_action(&self, action: UiAction, ctx: &PluginContext<'_>) {
      // The first click on a song only marks it.
      let is_marking = action.key == view::PLAY_TRACK && action.clicks == 1;
      if together::is_ended_by(action.key) && !is_marking {
         together::stop();
      }
      match action.key {
         view::OPEN => source::open(soloist::page().unwrap_or("spotify:")),
         _ if preferences::on_action(action) => {
            keyboard::choose(None);
            shortcuts::stop_recording();
            ctx.save_store_async(preferences::current().to_json());
            #[cfg(not(test))]
            soloist::configure(soloist_key(ctx), preferences::current().sound);
            worker::redraw(true);
         },
         view::ACTIVITY => activity::show(action.arg != 0),
         view::VOLUME_HOVER => {
            volume::hover(action.arg != 0);
            worker::redraw(false);
         },
         // Off, on, on with suggestions, and off again.
         view::SHUFFLE if suggestions::turn_on() => worker::redraw(false),
         _ if overlay::on_action(action) => library::wake_up(),
         _ => {
            if let Some(command) = command_for(action) {
               worker::send(command);
               // Pausing can make the player disappear.
               worker::redraw(command == Command::Toggle && ctx.bool(HIDE_WHEN_PAUSED));
            }
         },
      }
      // Not while an edge is still held, or it would save every step of that.
      if resizing::held().is_none() && preferences::take_changed() {
         ctx.save_store_async(preferences::current().to_json());
      }
   }
}

/// `None` if it's turned off.
#[cfg_attr(test, allow(dead_code))]
fn soloist_key<'a>(ctx: &'a PluginContext<'_>) -> Option<&'a str> {
   ctx.bool(PLAY_HERE).then(|| ctx.str(SOLOIST_KEY))
}

fn wanted(ctx: &PluginContext<'_>) -> Wanted {
   Wanted {
      other_devices: ctx.bool(OTHER_DEVICES),
      volume:        ctx.bool(VOLUME),
      lyrics:        ctx.bool(LYRICS),
   }
}

/// What to tell Spotify. The player itself already shows the change after this.
fn command_for(action: UiAction) -> Option<Command> {
   let time = source::now_ms();
   match action.key {
      view::PREVIOUS => Some(Command::Previous),
      view::NEXT => Some(Command::Next),
      view::TOGGLE => {
         worker::change(|now| {
            now.toggle(time);
            Some(Command::Toggle)
         })
      },
      view::SHUFFLE => {
         suggestions::turn_off();
         worker::change(|now| now.toggle_shuffle(time)).map(Command::Shuffle)
      },
      view::REPEAT => worker::change(|now| now.next_repeat(time)).map(Command::Repeat),
      view::SEEK => {
         worker::change(|now| {
            let ms = view::position_of(action.arg, now.song().duration_ms);
            now.seek(ms, time);
            Some(Command::Seek(ms))
         })
      },
      view::VOLUME => {
         let percent = action.arg.min(100) as u8;
         worker::change(|now| now.set_volume(percent, time)).map(Command::Volume)
      },
      view::MUTE => worker::change(|now| now.toggle_mute(time)).map(Command::Volume),
      _ => None,
   }
}
