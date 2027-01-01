//! Spotify's own volume, right of the other buttons. It works like on YouTube:
//! a speaker that mutes, and a slider that is only there while the mouse is on
//! it.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   LengthVal,
};

use super::{
   super::{
      language::say_with,
      parts::{
         Area,
         Drag,
         Glyph,
         Panel,
      },
      scroll,
      state::NowPlaying,
   },
   Looks,
   MUTE,
   VOLUME,
   VOLUME_HOVER,
   buttons::button,
   style::{
      FULL,
      ZERO,
      boxed,
      edges,
      panel,
      px,
      round,
   },
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

const BUTTON: f32 = 28.0;
/// It uses the space up to the edge of the player, but not more than this.
const MAX_WIDTH: f32 = 96.0;
/// Height you can grab, the visible line is thinner.
const SLIDER: f32 = 20.0;
const LINE: f32 = 3.0;
const KNOB: f32 = 10.0;

/// `None` if the volume of this device can't be changed.
pub(super) fn volume(now: &NowPlaying, looks: Looks) -> Option<Ui> {
   let percent = now.song().volume?;
   let is_open = looks.volume_open;
   let speaker = if percent == 0 {
      button(MUTE, 0, Glyph::Muted, "Unmute", false, BUTTON)
   } else {
      button(
         MUTE,
         0,
         Glyph::Volume,
         &say_with("Mute ({}%)", percent),
         false,
         BUTTON,
      )
   };
   let mut parts = vec![speaker];
   if is_open {
      parts.push(slider(VOLUME, None, f32::from(percent) / 100.0));
   }
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      width: if is_open {
         FULL
      } else {
         Some(LengthVal::DevicePx(BUTTON))
      },
      max_width: if looks.big { None } else { px(MAX_WIDTH) },
      height: Some(LengthVal::DevicePx(BUTTON)),
      corner_radii: round(BUTTON / 2.0),
      ..ElementStyle::default()
   };
   Some(boxed(Panel {
      ground: (!looks.big).then_some((UiColor::Muted, 0.18)),
      // Always open in the big player.
      hover: (!looks.big).then_some(VOLUME_HOVER),
      area: looks.big.then_some(Area {
         index: scroll::VOLUME,
         width: 0.0,
      }),
      ..panel(look, parts)
   }))
}

/// A line on both sides of the knob, `volume` is from 0 to 1. For `key` and `end`
/// see [`Drag`].
pub(crate) fn slider(key: u32, end: Option<u32>, volume: f32) -> Ui {
   let knob = ElementStyle {
      width: px(KNOB),
      height: px(KNOB),
      flex_shrink: Some(0.0),
      corner_radii: round(KNOB / 2.0),
      ..ElementStyle::default()
   };
   let knob = boxed(Panel {
      ground: Some((UiColor::Strong, 1.0)),
      ..panel(knob, Vec::new())
   });
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      flex_grow: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      height: px(SLIDER),
      margin: edges(0.0, 8.0, 0.0, 0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      drag: Some(Drag {
         key,
         knob: KNOB / SLIDER,
         is_vertical: false,
         end,
      }),
      ..panel(look, vec![
         line(volume, UiColor::Strong, 1.0),
         knob,
         line(1.0 - volume, UiColor::Muted, 0.35),
      ])
   })
}

/// Takes this share of the space next to the knob.
fn line(share: f32, color: UiColor, opacity: f32) -> Ui {
   let look = ElementStyle {
      flex_grow: Some(share),
      width: ZERO,
      height: px(LINE),
      corner_radii: round(LINE / 2.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((color, opacity)),
      ..panel(look, Vec::new())
   })
}
