//! Shuffle, previous, play/pause, next and repeat, with the volume next to them.

use phencord_themes::{
   AlignVal,
   ElementStyle,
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
   Looks,
   NEXT,
   PREVIOUS,
   REPEAT,
   SHUFFLE,
   TOGGLE,
   style::{
      FULL,
      GREEN,
      ZERO,
      boxed,
      edges,
      panel,
      px,
   },
   volume::volume,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

pub(super) const BUTTON: f32 = 32.0;
pub(super) const MARGIN_TOP: f32 = 4.0;

pub(super) fn buttons(now: &NowPlaying, looks: Looks) -> Ui {
   let song = now.song();
   let mut row = Vec::with_capacity(5);
   if let Some(on) = song.shuffle {
      let tooltip = if on { "Shuffle is on" } else { "Shuffle is off" };
      row.push(button(SHUFFLE, Glyph::Shuffle, tooltip, on, BUTTON));
   }
   row.push(button(PREVIOUS, Glyph::Previous, "Previous", false, BUTTON));
   row.push(toggle(now));
   row.push(button(NEXT, Glyph::Next, "Next", false, BUTTON));
   if let Some(repeat) = song.repeat {
      row.push(match repeat {
         Repeat::Off => button(REPEAT, Glyph::Repeat, "Repeat is off", false, BUTTON),
         Repeat::All => button(REPEAT, Glyph::Repeat, "Repeats everything", true, BUTTON),
         Repeat::One => button(REPEAT, Glyph::RepeatOne, "Repeats this song", true, BUTTON),
      });
   }
   let buttons = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(4.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      margin: edges(MARGIN_TOP, 0.0, 0.0, 0.0),
      height: Some(LengthVal::DevicePx(BUTTON)),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   // An equally wide side on the left keeps the buttons in the middle.
   boxed(panel(look, vec![
      side(None),
      boxed(panel(buttons, row)),
      side(volume(now, looks.volume_open)),
   ]))
}

/// Half of the space that the buttons leave free.
fn side(child: Option<Ui>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      width: ZERO,
      min_width: ZERO,
      flex_grow: Some(1.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, child.into_iter().collect()))
}

/// Play or pause, the folded player has this one too.
pub(super) fn toggle(now: &NowPlaying) -> Ui {
   if now.song().is_playing {
      button(TOGGLE, Glyph::Pause, "Pause", false, BUTTON)
   } else {
      button(TOGGLE, Glyph::Play, "Play", false, BUTTON)
   }
}

pub(super) fn button(key: u32, glyph: Glyph, tooltip: &str, is_on: bool, size: f32) -> Ui {
   let (icon, fallback) = stand_in(glyph);
   Part::GlyphButton(GlyphButton {
      glyph,
      icon,
      fallback,
      tooltip: tooltip.to_owned(),
      size,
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
      Glyph::Volume => ("VoiceNormal", "🔊"),
      Glyph::Muted => ("VoiceNormal", "🔇"),
   }
}
