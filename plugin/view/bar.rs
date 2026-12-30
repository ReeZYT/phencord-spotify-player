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
      effects::{
         self,
         BarStyle,
      },
      parts::Panel,
      state::NowPlaying,
      text,
   },
   SEEK,
   effects::{
      effect,
      line_at,
   },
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
   tokens::{
      DARK,
      GREEN,
      WHITE,
      ground,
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
const TIMES: f32 = 16.0;
/// Everything in this file together.
pub(super) const fn height(style: BarStyle) -> f32 {
   MARGIN_TOP + super::effects::height(style) + TIMES
}

pub(super) fn bar(now: &NowPlaying, time: u64, style: BarStyle) -> Ui {
   bar_with_mouse(now, time, style, None)
}

/// `mouse` is how far the mouse is along the bar (0 to 1). It shows the time that a
/// click goes to.
pub(super) fn bar_with_mouse(now: &NowPlaying, time: u64, style: BarStyle, mouse: Option<f32>) -> Ui {
   let song = now.song();
   let progress = match song.duration_ms {
      0 => 0.0,
      duration => (now.position(time) as f64 / duration as f64) as f32,
   };
   let mut parts = Vec::new();
   let can_click = song.can_seek && song.duration_ms > 0;
   let mouse = mouse.filter(|_| can_click);
   let effect = effect(style, &effects::frame(song.is_playing), progress);
   parts.push(effect.unwrap_or_else(|| track(progress, mouse)));
   if let Some(mouse) = mouse {
      parts.push(knob(progress, line_at(style)));
      parts.push(preview(mouse, song.duration_ms));
   }
   if can_click {
      parts.push(click_areas());
   }
   let look = ElementStyle {
      position: Some(PositionVal::Relative),
      width: FULL,
      height: px(super::effects::height(style)),
      margin: edges(MARGIN_TOP, 0.0, 0.0, 0.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, parts))
}

/// The visible line, filled up to `progress` (0 to 1). A bit brighter up to the
/// mouse.
fn track(progress: f32, mouse: Option<f32>) -> Ui {
   let filled = |part: f32, ground| {
      let look = ElementStyle {
         position: Some(PositionVal::Absolute),
         inset: EdgeLengths {
            top: ZERO,
            left: ZERO,
            ..EdgeLengths::default()
         },
         width: Some(LengthVal::Fraction(part)),
         height: FULL,
         corner_radii: round(2.0),
         ..ElementStyle::default()
      };
      boxed(Panel {
         ground: Some(ground),
         ..panel(look, Vec::new())
      })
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
   let color = if mouse.is_some() { GREEN } else { UiColor::Strong };
   let mut parts: Vec<Ui> = mouse.map(|mouse| filled(mouse, (UiColor::Strong, 0.3))).into_iter().collect();
   parts.push(filled(progress, (color, 1.0)));
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::BAR)),
      ..panel(track, parts)
   })
}

/// Something with this width whose middle is at `part` of the bar.
fn at(part: f32, width: f32, top: f32, child: Ui) -> Ui {
   let look = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top: px(top),
         left: Some(LengthVal::Fraction(part)),
         ..EdgeLengths::default()
      },
      width: px(width),
      margin: edges(0.0, 0.0, 0.0, -width / 2.0),
      justify_content: Some(JustifyVal::Center),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![child]))
}

fn knob(progress: f32, middle: f32) -> Ui {
   const SIDE: f32 = 12.0;
   let look = ElementStyle {
      width: px(SIDE),
      height: px(SIDE),
      corner_radii: round(SIDE / 2.0),
      ..ElementStyle::default()
   };
   let knob = Panel {
      ground: Some((UiColor::Strong, 1.0)),
      ..panel(look, Vec::new())
   };
   at(progress, SIDE, middle - SIDE / 2.0, boxed(knob))
}

/// The time at the mouse, above the bar.
fn preview(mouse: f32, duration_ms: u64) -> Ui {
   let ms = (f64::from(mouse) * duration_ms as f64) as u64;
   let look = ElementStyle {
      padding: edges(1.0, 6.0, 1.0, 6.0),
      corner_radii: round(4.0),
      ..ElementStyle::default()
   };
   let label = Panel {
      ground: Some((WHITE, 1.0)),
      ..panel(look, vec![line(text::time(ms), 12.0, 16.0, 600.0, DARK)])
   };
   at(mouse, 64.0, -20.0, boxed(label))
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
