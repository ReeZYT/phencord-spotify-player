//! Shuffle, previous, play/pause, next and repeat, with the volume on the right.
//! Left of them is the button that moves the music to another device, and the one
//! that hides it from others.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   LengthVal,
};

use super::{
   super::{
      language::say,
      parts::{
         Glyph,
         GlyphButton,
         Panel,
         Part,
      },
      state::{
         NowPlaying,
         Repeat,
      },
   },
   ACTIVITY,
   DEVICES,
   Looks,
   NEXT,
   PREVIOUS,
   REPEAT,
   SHUFFLE,
   TOGGLE,
   big::devices_tooltip,
   style::{
      FULL,
      ZERO,
      boxed,
      edges,
      panel,
      px,
   },
   tokens::GREEN,
   volume::volume,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

pub(super) const BUTTON: f32 = 32.0;
pub(super) const MARGIN_TOP: f32 = 4.0;

/// Shuffle, previous, `toggle`, next and repeat.
pub(super) fn controls(now: &NowPlaying, toggle: Ui, gap: f32) -> Ui {
   let song = now.song();
   let mut row = Vec::with_capacity(5);
   if let Some(on) = song.shuffle {
      let (glyph, tooltip) = match (on, song.is_smart) {
         (false, _) => (Glyph::Shuffle, "Shuffle is off"),
         (true, false) => (Glyph::Shuffle, "Shuffle is on"),
         (true, true) => (Glyph::SmartShuffle, "Shuffle with suggestions is on"),
      };
      row.push(button(SHUFFLE, 0, glyph, tooltip, on, BUTTON));
   }
   if song.is_idle {
      row.push(toggle);
   } else {
      row.push(button(PREVIOUS, 0, Glyph::Previous, "Previous", false, BUTTON));
      row.push(toggle);
      row.push(button(NEXT, 0, Glyph::Next, "Next", false, BUTTON));
   }
   if let Some(repeat) = song.repeat {
      row.push(match repeat {
         Repeat::Off => button(REPEAT, 0, Glyph::Repeat, "Repeat is off", false, BUTTON),
         Repeat::All => button(REPEAT, 0, Glyph::Repeat, "Repeats everything", true, BUTTON),
         Repeat::One => button(REPEAT, 0, Glyph::RepeatOne, "Repeats this song", true, BUTTON),
      });
   }
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(gap),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, row))
}

/// Opens the list of your devices. It's green while the music plays on another one
/// than this PC.
pub(super) fn devices(now: &NowPlaying) -> Option<Ui> {
   let song = now.song();
   song.can_move.then(|| {
      let tooltip = devices_tooltip(song.is_elsewhere, song.device.as_deref());
      let button = button(DEVICES, 0, Glyph::Devices, &tooltip, song.is_elsewhere, BUTTON);
      let look = ElementStyle {
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      boxed(Panel {
         tells_place: true,
         ..panel(look, vec![button])
      })
   })
}

/// An eye, green while others see in your status what you listen to.
fn activity(is_shown: bool) -> Ui {
   let (glyph, tooltip) = if is_shown {
      (Glyph::Eye, "Others see what you listen to")
   } else {
      (Glyph::EyeOff, "Nobody sees what you listen to")
   };
   button(ACTIVITY, u64::from(!is_shown), glyph, tooltip, is_shown, BUTTON)
}

pub(super) fn buttons(now: &NowPlaying, looks: Looks) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      margin: edges(MARGIN_TOP, 0.0, 0.0, 0.0),
      height: Some(LengthVal::DevicePx(BUTTON)),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   // Both sides are equally wide, that keeps the buttons in the middle.
   boxed(panel(look, vec![
      side(devices(now).into_iter().chain(looks.activity.map(activity))),
      controls(now, toggle(now), 4.0),
      side(volume(now, looks)),
   ]))
}

/// Half of the space that the buttons leave free.
fn side(children: impl IntoIterator<Item = Ui>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      width: ZERO,
      min_width: ZERO,
      flex_grow: Some(1.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, children.into_iter().collect()))
}

/// Play or pause, the folded player has this one too.
pub(super) fn toggle(now: &NowPlaying) -> Ui {
   if now.song().is_playing {
      button(TOGGLE, 0, Glyph::Pause, "Pause", false, BUTTON)
   } else {
      button(TOGGLE, 0, Glyph::Play, "Play", false, BUTTON)
   }
}

pub(crate) fn button(key: u32, arg: u64, glyph: Glyph, tooltip: &str, is_on: bool, size: f32) -> Ui {
   let color = if is_on { GREEN } else { UiColor::Muted };
   button_in(color, UiAction::new(key, arg), glyph, tooltip, size)
}

/// The same in any color.
pub(super) fn button_in(color: UiColor, action: UiAction, glyph: Glyph, tooltip: &str, size: f32) -> Ui {
   let (icon, fallback) = stand_in(glyph);
   Part::GlyphButton(GlyphButton {
      glyph,
      icon,
      fallback,
      tooltip: say(tooltip).to_owned(),
      size,
      color,
      action,
   })
   .into()
}

/// Discord's closest icon and a character, in case our own drawing can't be
/// shown. Our drawing needs an icon that Discord really has, or it's only the
/// character.
const fn stand_in(glyph: Glyph) -> (&'static str, &'static str) {
   match glyph {
      Glyph::Shuffle | Glyph::SmartShuffle => ("ArrowsLeftRight", "⇄"),
      Glyph::Previous => ("SkipBackward", "⏮"),
      Glyph::Play => ("Play", "▶"),
      Glyph::Pause => ("Pause", "❚❚"),
      Glyph::Next => ("SkipForward", "⏭"),
      Glyph::Repeat | Glyph::RepeatOne => ("Refresh", "↻"),
      Glyph::Volume => ("VoiceNormal", "🔊"),
      Glyph::Muted => ("VoiceNormal", "🔇"),
      Glyph::Devices => ("Menu", "≡"),
      Glyph::Expand => ("Maximize", "⤢"),
      Glyph::Playing => ("Play", "▶"),
      Glyph::Lyrics => ("VoiceNormal", "♪"),
      Glyph::Queue => ("Menu", "≡"),
      Glyph::Info => ("CircleInformation", "i"),
      Glyph::Home => ("Menu", "⌂"),
      Glyph::Friends => ("Menu", "☺"),
      Glyph::Heart => ("Star", "♥"),
      Glyph::HeartLine => ("StarOutline", "♡"),
      Glyph::Plus | Glyph::PlusCircle => ("PlusSmall", "+"),
      Glyph::Back => ("SkipBackward", "‹"),
      Glyph::Forward => ("SkipForward", "›"),
      Glyph::Full => ("Maximize", "⛶"),
      Glyph::Eye => ("CheckmarkSmall", "◉"),
      Glyph::EyeOff => ("CheckmarkSmall", "○"),
      _ => ("CheckmarkSmall", "✓"),
   }
}
