//! `SpotifyPlayer`: what Spotify plays, above the panel with the own name.
//!
//! Windows knows the song, its picture and the place in it, and passes the
//! clicks on to Spotify (`session`). A thread asks it once a second (`worker`),
//! `state` keeps the time in between, and `view` says how it looks.

#[cfg_attr(not(target_os = "windows"), allow(dead_code))] mod cover;
pub(crate) mod glyphs;
pub(crate) mod parts;
// Tests never start the thread that asks Spotify.
#[cfg_attr(test, allow(dead_code))]
#[cfg_attr(not(target_os = "windows"), path = "session_none.rs")]
mod session;
mod state;
#[cfg(test)] mod tests;
mod text;
mod view;
#[cfg_attr(test, allow(dead_code))] mod worker;

use std::sync::atomic::{
   AtomicBool,
   Ordering,
};

use serde_json::json;
use worker::Command;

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

/// Discord's stack of the voice panel and the one with the own name.
const PANELS: &str = "user-panels";
const SHOW_ALBUM: &str = "showAlbum";
const HIDE_PAUSED: &str = "hideWhenPaused";
const IS_FOLDED: &str = "folded";

pub const SPEC: PluginSpec = PluginSpec {
   id:               "spotifyPlayer",
   name:             "SpotifyPlayer",
   description:      "Shows the song that Spotify plays above your name, with its cover, a bar to jump in it and the buttons",
   authors:          &["ReeZ"],
   tags:             &["Media", "Activity"],
   required:         false,
   hidden:           false,
   requires_restart: false,
   default_enabled:  false,
   dependencies:     &[],
   capabilities:     HookCaps(HookCaps::UI.0 | HookCaps::LOCAL_STORE.0),
   settings:         &[
      SettingDef {
         key:              SHOW_ALBUM,
         label:            "Show the album",
         description:      "A third line below the artist",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              HIDE_PAUSED,
         label:            "Hide while paused",
         description:      "The player comes back when the music does",
         kind:             SettingKind::Bool { default: false },
         requires_restart: false,
      },
   ],
};

static FOLDED: AtomicBool = AtomicBool::new(false);

pub struct SpotifyPlayer;

impl NativePlugin for SpotifyPlayer {
   fn spec(&self) -> &'static PluginSpec {
      &SPEC
   }

   fn on_enable(&self, ctx: &PluginContext<'_>) {
      let folded = ctx.load_store()[IS_FOLDED].as_bool().unwrap_or(false);
      FOLDED.store(folded, Ordering::Relaxed);
      #[cfg(not(test))]
      worker::start();
   }

   fn on_disable(&self, _ctx: &PluginContext<'_>) {
      worker::stop();
   }

   fn on_settings_changed(&self, _ctx: &PluginContext<'_>) {}

   fn ui_targets(&self) -> &'static [UiTarget] {
      &[UiTarget::Id(PANELS)]
   }

   fn on_ui(&self, node: &mut UiNode<'_>, ctx: &PluginContext<'_>) {
      worker::laid_out(node.view_id());
      let Some(now) = worker::current() else {
         return;
      };
      if ctx.bool(HIDE_PAUSED) && !now.song().is_playing {
         return;
      }
      let looks = view::Looks {
         album:  ctx.bool(SHOW_ALBUM),
         folded: FOLDED.load(Ordering::Relaxed),
      };
      if node.insert(0, &view::room(&now, looks)) {
         node.push(&view::pinned(&now, session::now_ms(), looks));
      }
   }

   fn on_ui_action(&self, action: UiAction, ctx: &PluginContext<'_>) {
      let time = session::now_ms();
      let command = match action.key {
         view::TOGGLE => {
            worker::change(|now| {
               now.toggle(time);
               Some(Command::Toggle)
            })
         },
         view::PREVIOUS => Some(Command::Previous),
         view::NEXT => Some(Command::Next),
         view::SHUFFLE => worker::change(|now| now.toggle_shuffle(time)).map(Command::Shuffle),
         view::REPEAT => worker::change(|now| now.turn_repeat(time)).map(Command::Repeat),
         view::SEEK => {
            worker::change(|now| {
               let ms = view::place_of(action.arg, now.song().duration_ms);
               now.seek(ms, time);
               Some(Command::Seek(ms))
            })
         },
         view::OPEN => {
            session::open_spotify();
            None
         },
         view::FOLD => {
            let folded = !FOLDED.fetch_xor(true, Ordering::Relaxed);
            ctx.save_store_async(json!({ IS_FOLDED: folded }));
            worker::redraw(true);
            None
         },
         _ => None,
      };
      if let Some(command) = command {
         worker::send(command);
         // It is another height without the player.
         worker::redraw(action.key == view::TOGGLE && ctx.bool(HIDE_PAUSED));
      }
   }
}
