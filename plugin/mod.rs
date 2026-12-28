//! SpotifyPlayer: shows the current song above your own name.
//!
//! - `source` gets the song from Spotify, on this PC or on another device
//! - `worker` does that on its own thread, about once a second
//! - `state` holds the current song and keeps the time running in between
//! - `lyrics` finds the lyrics and knows which line is sung when
//! - `view` is the layout, `parts` and `host` draw what Phencord can't

#[cfg_attr(not(target_os = "windows"), allow(dead_code))] mod cover;
pub(crate) mod glyphs;
#[cfg_attr(test, allow(dead_code))] mod lyrics;
pub(crate) mod parts;
#[cfg_attr(test, allow(dead_code))] mod source;
mod state;
#[cfg(test)] mod tests;
mod text;
mod view;
#[cfg_attr(test, allow(dead_code))] mod worker;

use std::sync::atomic::{
   AtomicBool,
   Ordering,
};

use serde_json::{
   Value,
   json,
};
use worker::{
   Command,
   Wanted,
};

use super::api::{
   HookCaps,
   NativePlugin,
   PluginContext,
   PluginSpec,
   SettingDef,
   SettingKind,
   UiAction,
   UiNode,
   UiTarget,
};

/// Discord's id for the panel with your name, mute button and so on.
const USER_PANEL: &str = "user-panels";

// Keys in Phencord's config.
const SHOW_ALBUM: &str = "showAlbum";
const HIDE_WHEN_PAUSED: &str = "hideWhenPaused";
const OTHER_DEVICES: &str = "otherDevices";
const LYRICS: &str = "lyrics";
const VOLUME: &str = "volume";
const LYRICS_ROWS: &str = "lyricsRows";
const FOLDED: &str = "folded";

pub const SPEC: PluginSpec = PluginSpec {
   id:               "spotifyPlayer",
   name:             "SpotifyPlayer",
   description:      "Shows the current Spotify song above your name, with cover, progress bar and buttons",
   authors:          &["ReeZ"],
   tags:             &["Media", "Activity"],
   required:         false,
   hidden:           false,
   requires_restart: false,
   default_enabled:  false,
   dependencies:     &[],
   capabilities:     HookCaps(HookCaps::UI.0 | HookCaps::LOCAL_STORE.0 | HookCaps::GATEWAY.0),
   settings:         &[
      SettingDef {
         key:              OTHER_DEVICES,
         label:            "Other devices",
         description:      "Also show what plays on your phone and so on. Uses the Spotify account that is linked to Discord",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              VOLUME,
         label:            "Volume slider",
         description:      "Changes the volume in Spotify, not the one in Windows. Needs Spotify Premium and the setting \"Other devices\"",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              LYRICS,
         label:            "Lyrics",
         description:      "Shows the line that is sung right now. Sends title, artist, album and length of the song to lrclib.net",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              LYRICS_ROWS,
         label:            "Lines of lyrics",
         description:      "How many lines you see at once. A long one can take up two",
         kind:             SettingKind::Number {
            default: 3.0,
            min:     1.0,
            max:     10.0,
            step:    1.0,
            unit:    "",
         },
         requires_restart: false,
      },
      SettingDef {
         key:              SHOW_ALBUM,
         label:            "Show the album",
         description:      "Third line below the artist",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              HIDE_WHEN_PAUSED,
         label:            "Hide while paused",
         description:      "The player is gone until the music plays again",
         kind:             SettingKind::Bool { default: false },
         requires_restart: false,
      },
   ],
};

static IS_FOLDED: AtomicBool = AtomicBool::new(false);
static IS_VOLUME_OPEN: AtomicBool = AtomicBool::new(false);

pub struct SpotifyPlayer;

impl NativePlugin for SpotifyPlayer {
   fn spec(&self) -> &'static PluginSpec {
      &SPEC
   }

   fn on_enable(&self, ctx: &PluginContext<'_>) {
      let folded = ctx.load_store()[FOLDED].as_bool().unwrap_or(false);
      IS_FOLDED.store(folded, Ordering::Relaxed);
      worker::set_wanted(wanted(ctx));
      #[cfg(not(test))]
      worker::start();
   }

   fn on_disable(&self, _ctx: &PluginContext<'_>) {
      worker::stop();
   }

   fn on_settings_changed(&self, ctx: &PluginContext<'_>) {
      worker::set_wanted(wanted(ctx));
      worker::hurry();
   }

   /// Everything that happens in Discord, also when your own status changes.
   fn on_gateway_event(&self, event: &str, data: &Value, _ctx: &PluginContext<'_>) {
      if source::on_event(event, data) {
         worker::hurry();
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
         folded:      IS_FOLDED.load(Ordering::Relaxed),
         lyrics_rows: ctx.usize(LYRICS_ROWS),
         volume_open: IS_VOLUME_OPEN.load(Ordering::Relaxed),
      };
      if node.insert(0, &view::spacer(&now, looks)) {
         node.push(&view::pinned(&now, source::now_ms(), looks));
      }
   }

   fn on_ui_action(&self, action: UiAction, ctx: &PluginContext<'_>) {
      match action.key {
         view::OPEN => source::open_spotify(),
         view::FOLD => {
            let folded = !IS_FOLDED.fetch_xor(true, Ordering::Relaxed);
            ctx.save_store_async(json!({ FOLDED: folded }));
            worker::redraw(true);
         },
         view::VOLUME_HOVER => {
            IS_VOLUME_OPEN.store(action.arg != 0, Ordering::Relaxed);
            worker::redraw(false);
         },
         _ => {
            let Some(command) = command_for(action) else {
               return;
            };
            worker::send(command);
            // Pausing can make the player disappear.
            worker::redraw(command == Command::Toggle && ctx.bool(HIDE_WHEN_PAUSED));
         },
      }
   }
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
      view::SHUFFLE => worker::change(|now| now.toggle_shuffle(time)).map(Command::Shuffle),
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
