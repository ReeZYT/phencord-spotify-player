//! Shuffle, previous, play/pause, next and repeat.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
   LengthVal,
};

use super::{
   super::{
      parts::{
         Glyph,
         GlyphButton,
         Part,
      },
      state::{
         NowPlaying,
         Repeat,
      },
   },
   NEXT,
   PREVIOUS,
   REPEAT,
   SHUFFLE,
   TOGGLE,
   style::{
      FULL,
      boxed,
      edges,
      panel,
      px,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const GREEN: UiColor = UiColor::Rgb(0x001E_D760);
pub(super) const BUTTON: f32 = 32.0;
pub(super) const MARGIN_TOP: f32 = 4.0;

pub(super) fn buttons(now: &NowPlaying) -> Ui {
   let song = now.song();
   let mut row = Vec::with_capacity(5);
   if let Some(on) = song.shuffle {
      let tooltip = if on { "Shuffle is on" } else { "Shuffle is off" };
      row.push(button(SHUFFLE, Glyph::Shuffle, tooltip, on));
   }
   row.push(button(PREVIOUS, Glyph::Previous, "Previous", false));
   row.push(toggle(now));
   row.push(button(NEXT, Glyph::Next, "Next", false));
   if let Some(repeat) = song.repeat {
      row.push(match repeat {
         Repeat::Off => button(REPEAT, Glyph::Repeat, "Repeat is off", false),
         Repeat::All => button(REPEAT, Glyph::Repeat, "Repeats everything", true),
         Repeat::One => button(REPEAT, Glyph::RepeatOne, "Repeats this song", true),
      });
   }
   let look = ElementStyle {
      justify_content: Some(JustifyVal::Center),
      align_items: Some(AlignVal::Center),
      column_gap: px(4.0),
      margin: edges(MARGIN_TOP, 0.0, 0.0, 0.0),
      height: Some(LengthVal::DevicePx(BUTTON)),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, row))
}

/// Play or pause, the folded player has this one too.
pub(super) fn toggle(now: &NowPlaying) -> Ui {
   if now.song().is_playing {
      button(TOGGLE, Glyph::Pause, "Pause", false)
   } else {
      button(TOGGLE, Glyph::Play, "Play", false)
   }
}

fn button(key: u32, glyph: Glyph, tooltip: &str, is_on: bool) -> Ui {
   let (icon, fallback) = stand_in(glyph);
   Part::GlyphButton(GlyphButton {
      glyph,
      icon,
      fallback,
      tooltip: tooltip.to_owned(),
      size: BUTTON,
      color: if is_on { GREEN } else { UiColor::Muted },
      action: UiAction::new(key, 0),
   })
   .into()
}

/// Discord's closest icon and a character, in case our own drawing can't be
/// shown.
const fn stand_in(glyph: Glyph) -> (&'static str, &'static str) {
   match glyph {
      Glyph::Shuffle => ("ArrowsLeftRight", "⇄"),
      Glyph::Previous => ("SkipBackward", "⏮"),
      Glyph::Play => ("Play", "▶"),
      Glyph::Pause => ("Pause", "❚❚"),
      Glyph::Next => ("SkipForward", "⏭"),
      Glyph::Repeat | Glyph::RepeatOne => ("Refresh", "↻"),
   }
}
