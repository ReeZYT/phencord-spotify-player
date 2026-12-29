//! SpotifyPlayer: shows the current song above your own name.
//!
//! - `source` gets the song from Spotify, on this PC or on another device
//! - `soloist` plays music without the Spotify app
//! - `worker` does that on its own thread, about once a second
//! - `state` holds the current song and keeps the time running in between
//! - `library` has your playlists and the search, for the big player
//! - `account` is a login of our own, only for changing playlists
//! - `lyrics` finds the lyrics and knows which line is sung when
//! - `keyboard` moves around in the big player
//! - `scroll` knows how far its lists are scrolled
//! - `view` is the layout, `parts` and `host` draw what Phencord can't

#[cfg_attr(test, allow(dead_code))] mod account;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))] mod cover;
mod fade;
#[cfg_attr(test, allow(dead_code))] mod files;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))] mod glow;
pub(crate) mod glyphs;
mod keyboard;
#[cfg_attr(test, allow(dead_code))] mod library;
#[cfg_attr(test, allow(dead_code))] mod lyrics;
mod overlay;
pub(crate) mod parts;
mod popup;
mod scroll;
#[cfg_attr(test, allow(dead_code))] mod soloist;
#[cfg_attr(test, allow(dead_code))] mod source;
mod state;
mod suggestions;
#[cfg(test)] mod tests;
mod text;
#[cfg_attr(test, allow(dead_code))] mod ticker;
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
const PLAY_HERE: &str = "playHere";
const SOLOIST_KEY: &str = "soloistKey";
const CLIENT_ID: &str = "spotifyClientId";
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
         key:              PLAY_HERE,
         label:            "Play without the Spotify app",
         description:      "Discord becomes a Spotify device of its own. Downloads Spotify's player Soloist, needs Spotify Premium and a key",
         kind:             SettingKind::Bool { default: false },
         requires_restart: false,
      },
      SettingDef {
         key:              SOLOIST_KEY,
         label:            "Soloist key",
         description:      "Create it at developer.spotify.com/dashboard/soloist. Click into the field and paste it with Ctrl+V. It's like a password, so don't share it",
         kind:             SettingKind::String {
            default:     "",
            placeholder: "Paste your key here",
         },
         requires_restart: false,
      },
      SettingDef {
         key:              CLIENT_ID,
         label:            "Spotify client ID",
         description:      "Only needed to add songs to your playlists and to remove them. The README explains how to get one",
         kind:             SettingKind::String {
            default:     "",
            placeholder: "Paste your client ID here",
         },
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

#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use overlay::{
   give_up,
   is_big,
   is_big_visible,
   on_typed,
   on_wheel,
   window as big,
};
#[cfg_attr(not(target_os = "windows"), allow(unused_imports))]
pub(crate) use keyboard::on_key;
#[cfg_attr(any(test, not(target_os = "windows")), allow(unused_imports))]
pub(crate) use scroll::{
   is_ready as knows_lists,
   on_mouse,
   on_window,
};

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
      {
         worker::start();
         soloist::configure(soloist_key(ctx));
         account::configure(ctx.str(CLIENT_ID));
      }
   }

   fn on_disable(&self, _ctx: &PluginContext<'_>) {
      overlay::give_up();
      worker::stop();
      library::stop();
      suggestions::turn_off();
      soloist::configure(None);
      account::stop();
   }

   fn on_settings_changed(&self, ctx: &PluginContext<'_>) {
      worker::set_wanted(wanted(ctx));
      #[cfg(not(test))]
      {
         soloist::configure(soloist_key(ctx));
         account::configure(ctx.str(CLIENT_ID));
      }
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
         // Both players would react to the same slider otherwise.
         volume_open: IS_VOLUME_OPEN.load(Ordering::Relaxed) && !library::is_open(),
         big:         false,
      };
      if node.insert(0, &view::spacer(&now, looks)) {
         node.push(&view::pinned(&now, source::now_ms(), looks));
      }
   }

   fn on_ui_action(&self, action: UiAction, ctx: &PluginContext<'_>) {
      match action.key {
         view::OPEN => source::open(soloist::page().unwrap_or("spotify:")),
         view::MOVE => soloist::play_here(),
         view::FOLD => {
            let folded = !IS_FOLDED.fetch_xor(true, Ordering::Relaxed);
            ctx.save_store_async(json!({ FOLDED: folded }));
            worker::redraw(true);
         },
         view::VOLUME_HOVER => {
            IS_VOLUME_OPEN.store(action.arg != 0, Ordering::Relaxed);
            worker::redraw(false);
         },
         // Off, on, on with suggestions, and off again.
         view::SHUFFLE if suggestions::turn_on() => worker::redraw(false),
         _ if overlay::on_action(action) => {},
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
