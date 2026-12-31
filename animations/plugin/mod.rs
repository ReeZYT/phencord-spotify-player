//! Animations: chats, lists, menus and pages glide in instead of just being there.
//!
//! Discord builds every element again for each frame that it draws. We get the ones in
//! `places` right before that, and move and fade them a bit, less in every frame.
//!
//! - `places` are the elements that we animate
//! - `stage` knows what has just opened and what was there already
//! - `chats` is the same for messages, `group` lets rows follow each other
//! - `motion` is how something moves
//! - `host` writes that into Discord's element

mod chats;
mod group;
mod motion;
mod places;
mod stage;
#[cfg(test)] mod tests;

use std::{
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
   time::Instant,
};

use motion::{
   Feel,
   Style,
};
use stage::{
   Stage,
   Wanted,
};

use super::api::{
   HookCaps,
   NativePlugin,
   PluginContext,
   PluginSpec,
   SelectChoice,
   SettingDef,
   SettingKind,
   UiNode,
   UiTarget,
};

const STYLE: &str = "style";
const SPEED: &str = "speed";
const CHATS: &str = "chats";
const LISTS: &str = "lists";
const MENUS: &str = "menus";
const PAGES: &str = "pages";

const fn switch(key: &'static str, label: &'static str, description: &'static str) -> SettingDef {
   SettingDef {
      key,
      label,
      description,
      kind: SettingKind::Bool { default: true },
      requires_restart: false,
   }
}

pub const SPEC: PluginSpec = PluginSpec {
   id:               "animations",
   name:             "Animations",
   description:      "Chats, lists, menus and pages glide in. Stays off while animations are turned off in Windows",
   authors:          &["ReeZ"],
   tags:             &["Appearance", "Customisation"],
   required:         false,
   hidden:           false,
   requires_restart: false,
   default_enabled:  false,
   dependencies:     &[],
   capabilities:     HookCaps::UI,
   settings:         &[
      SettingDef {
         key:              STYLE,
         label:            "Style",
         description:      "How things come in",
         kind:             SettingKind::Select {
            default: "smooth",
            options: &[
               SelectChoice { label: "Smooth", value: "smooth" },
               SelectChoice { label: "Bouncy", value: "bouncy" },
               SelectChoice { label: "Only fade", value: "fade" },
            ],
         },
         requires_restart: false,
      },
      SettingDef {
         key:              SPEED,
         label:            "Speed",
         description:      "How long it takes",
         kind:             SettingKind::Select {
            default: "normal",
            options: &[
               SelectChoice { label: "Fast", value: "fast" },
               SelectChoice { label: "Normal", value: "normal" },
               SelectChoice { label: "Slow", value: "slow" },
            ],
         },
         requires_restart: false,
      },
      switch(CHATS, "Chats", "Messages when you open a chat, and new ones"),
      switch(LISTS, "Lists", "Channels, direct messages, members and friends"),
      switch(MENUS, "Menus", "Right click menus, the emoji picker, profiles and other popups"),
      switch(PAGES, "Settings", "The pages in Discord's settings"),
   ],
};

/// Discord draws on one thread only, so nobody ever waits for this.
static STAGE: Mutex<Option<Stage>> = Mutex::new(None);

fn stage() -> MutexGuard<'static, Option<Stage>> {
   STAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Animations;

impl NativePlugin for Animations {
   fn spec(&self) -> &'static PluginSpec {
      &SPEC
   }

   fn on_enable(&self, ctx: &PluginContext<'_>) {
      *stage() = Some(Stage::new(Instant::now(), wanted(ctx)));
   }

   fn on_disable(&self, _ctx: &PluginContext<'_>) {
      *stage() = None;
   }

   fn on_settings_changed(&self, ctx: &PluginContext<'_>) {
      if let Some(stage) = stage().as_mut() {
         stage.wanted = wanted(ctx);
      }
   }

   fn ui_targets(&self) -> &'static [UiTarget] {
      places::TARGETS
   }

   fn on_ui(&self, node: &mut UiNode<'_>, _ctx: &PluginContext<'_>) {
      // The window of a call has the same elements.
      if !crate::ui_tap::is_main_window(crate::theme_node::current_window()) {
         return;
      }
      let Some(place) = places::find(node) else {
         return;
      };
      let look = stage().as_mut().and_then(|stage| stage.see(place));
      if let Some(look) = look {
         if node.set_look(look.shift, look.opacity) {
            draw_again();
         }
      }
   }
}

fn wanted(ctx: &PluginContext<'_>) -> Wanted {
   Wanted {
      feel:  Feel {
         style: Style::from_setting(ctx.str(STYLE)),
         pace:  motion::pace(ctx.str(SPEED)),
      },
      chats: ctx.bool(CHATS),
      lists: ctx.bool(LISTS),
      menus: ctx.bool(MENUS),
      pages: ctx.bool(PAGES),
   }
}

/// Asks for one more frame, and only for the part of the window that moves. That one
/// asks for the next, so it stops by itself when everything is in place.
fn draw_again() {
   let is_asked = crate::ui_tap::current_view().is_some_and(crate::actions::notify_view);
   if !is_asked {
      crate::ui_tap::request_refresh();
   }
}
