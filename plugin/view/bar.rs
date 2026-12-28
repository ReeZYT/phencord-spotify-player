//! Progress bar with the times below it.

use phencord_themes::{
   EdgeLengths,
   ElementStyle,
   JustifyVal,
   LengthVal,
   OverflowVal,
   PositionVal,
};

use super::{
   super::{
      parts::Panel,
      state::NowPlaying,
      text,
   },
   SEEK,
   style::{
      FULL,
      ZERO,
      boxed,
      edges,
      line,
      panel,
      px,
      round,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

/// Discord only tells us which element was clicked, not where. So the bar is
/// covered with this many invisible ones to know the position.
pub(in super::super) const PARTS: u64 = 72;

const MARGIN_TOP: f32 = 2.0;
/// Height you can click, the visible line is only 4px.
const BAR: f32 = 16.0;
const TIMES: f32 = 16.0;
/// Everything in this file together.
pub(super) const HEIGHT: f32 = MARGIN_TOP + BAR + TIMES;

pub(super) fn bar(now: &NowPlaying, time: u64) -> Ui {
   let song = now.song();
   let progress = match song.duration_ms {
      0 => 0.0,
      duration => (now.position(time) as f64 / duration as f64) as f32,
   };
   let mut parts = vec![track(progress)];
   if song.can_seek && song.duration_ms > 0 {
      parts.push(click_areas());
   }
   let look = ElementStyle {
      position: Some(PositionVal::Relative),
      width: FULL,
      height: px(BAR),
      margin: edges(MARGIN_TOP, 0.0, 0.0, 0.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, parts))
}

/// The visible line, filled up to `progress` (0 to 1).
fn track(progress: f32) -> Ui {
   let filled = ElementStyle {
      width: Some(LengthVal::Fraction(progress)),
      height: FULL,
      corner_radii: round(2.0),
      ..ElementStyle::default()
   };
   let track = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top: px(6.0),
         left: ZERO,
         right: ZERO,
         bottom: None,
      },
      height: px(4.0),
      corner_radii: round(2.0),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   let filled = boxed(Panel {
      ground: Some((UiColor::Strong, 1.0)),
      ..panel(filled, Vec::new())
   });
   boxed(Panel {
      ground: Some((UiColor::Muted, 0.35)),
      ..panel(track, vec![filled])
   })
}

fn click_areas() -> Ui {
   let area = |part| {
      let look = ElementStyle {
         flex_grow: Some(1.0),
         height: FULL,
         ..ElementStyle::default()
      };
      boxed(Panel {
         press: Some(UiAction::new(SEEK, part)),
         ..panel(look, Vec::new())
      })
   };
   let look = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top:    ZERO,
         right:  ZERO,
         bottom: ZERO,
         left:   ZERO,
      },
      ..ElementStyle::default()
   };
   boxed(panel(look, (0..PARTS).map(area).collect()))
}

/// Where in the song a click on this part of the bar goes.
pub(in super::super) const fn position_of(part: u64, duration_ms: u64) -> u64 {
   if part == 0 {
      return 0;
   }
   // the middle of the part
   duration_ms * (2 * part + 1) / (2 * PARTS)
}

/// Current time on the left, length of the song on the right.
pub(super) fn times(now: &NowPlaying, time: u64) -> Ui {
   let label = |ms| line(text::time(ms), 12.0, TIMES, 400.0, UiColor::Muted);
   let row = ElementStyle {
      justify_content: Some(JustifyVal::SpaceBetween),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(row, vec![
      label(now.position(time)),
      label(now.song().duration_ms),
   ]))
}
