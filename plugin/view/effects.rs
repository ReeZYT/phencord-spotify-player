//! The other styles for the bar of the song, see `effects` for how they move.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   LengthVal,
   OverflowVal,
   PositionVal,
};

use super::{
   super::{
      effects::{
         BANDS,
         BarStyle,
         Frame,
         shapes::{
            BELOW,
            LINE,
            Shape,
            Sheet,
         },
      },
      parts::{
         Panel,
         Part,
      },
   },
   style::{
      FULL,
      ZERO,
      boxed,
      edges,
      panel,
      px,
      round,
   },
   tokens::{
      GREEN,
      ground,
   },
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

const LOW: f32 = 16.0;
/// For the ones that need more space.
const HIGH: f32 = 28.0;

/// Colors of the bars from left to right.
const RAINBOW: [[f32; 3]; 4] =
   [[255.0, 138.0, 48.0], [255.0, 92.0, 92.0], [226.0, 108.0, 226.0], [84.0, 164.0, 255.0]];
/// How much of the color is left in what is still to come.
const TO_COME: f32 = 0.35;
/// Both players are narrower than this.
const WIDEST: f32 = 560.0;

/// Height of the whole bar.
pub(super) const fn height(style: BarStyle) -> f32 {
   match style {
      BarStyle::Normal | BarStyle::Wave => LOW,
      BarStyle::Pulse | BarStyle::Spectrum => HIGH,
   }
}

/// How far the middle of the line is below the top.
pub(super) const fn line_at(style: BarStyle) -> f32 {
   match style {
      BarStyle::Normal | BarStyle::Wave => LOW / 2.0,
      BarStyle::Pulse | BarStyle::Spectrum => HIGH - BELOW,
   }
}

/// `None` if it's the normal line. `progress` is from 0 to 1.
pub(super) fn effect(style: BarStyle, frame: &Frame, progress: f32) -> Option<Ui> {
   let parts = match style {
      BarStyle::Normal => return None,
      BarStyle::Wave => wave(frame, progress),
      BarStyle::Pulse => pulse(frame, progress),
      BarStyle::Spectrum => vec![spectrum(frame, progress)],
   };
   let look = ElementStyle {
      inset: EdgeLengths {
         top:    ZERO,
         right:  ZERO,
         bottom: ZERO,
         left:   ZERO,
      },
      ..absolute()
   };
   Some(boxed(panel(look, parts)))
}

fn absolute() -> ElementStyle {
   ElementStyle {
      position: Some(PositionVal::Absolute),
      ..ElementStyle::default()
   }
}

/// Everything outside of the box is cut off.
fn cut(look: ElementStyle) -> ElementStyle {
   ElementStyle {
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..look
   }
}

/// Pictures next to each other. Too many of them don't matter, they are cut off.
fn tiles(shapes: Vec<Shape>, color: (UiColor, f32)) -> Ui {
   let tile = |shape| Part::Shape { shape, color }.into();
   boxed(panel(absolute(), shapes.into_iter().map(tile).collect()))
}

/// Shows only what was already played. Its child is as wide as the whole bar.
fn played(progress: f32, child: Ui) -> Option<Ui> {
   if progress < 0.002 {
      return None;
   }
   let from_start = |width| {
      ElementStyle {
         inset: EdgeLengths {
            top: ZERO,
            left: ZERO,
            bottom: ZERO,
            ..EdgeLengths::default()
         },
         width: Some(LengthVal::Fraction(width)),
         ..absolute()
      }
   };
   let whole = boxed(panel(from_start(1.0 / progress), vec![child]));
   Some(boxed(panel(cut(from_start(progress)), vec![whole])))
}

fn wave(frame: &Frame, progress: f32) -> Vec<Ui> {
   const HANDLE: [f32; 2] = [4.0, 14.0];
   let color = (UiColor::Strong, 1.0);
   let [width, height] = Sheet::Wave.cell();
   let count = (progress * WIDEST / width) as usize + 1;
   let shapes = (0..count).map(|index| Shape::wave(frame.swing, frame.phase, index == 0));
   let line = ElementStyle {
      margin: edges((LOW - height) / 2.0, 0.0, 0.0, 0.0),
      ..ElementStyle::default()
   };
   let line = boxed(panel(line, vec![tiles(shapes.collect(), color)]));
   let rest = ElementStyle {
      inset: EdgeLengths {
         top: px((LOW - LINE) / 2.0),
         right: ZERO,
         left: Some(LengthVal::Fraction(progress)),
         ..EdgeLengths::default()
      },
      height: px(LINE),
      corner_radii: round(LINE / 2.0),
      ..absolute()
   };
   // It also hides that the wave ends somewhere on a hill.
   let handle = ElementStyle {
      inset: EdgeLengths {
         top: px((LOW - HANDLE[1]) / 2.0),
         left: Some(LengthVal::Fraction(progress)),
         ..EdgeLengths::default()
      },
      margin: edges(0.0, 0.0, 0.0, -HANDLE[0] / 2.0),
      width: px(HANDLE[0]),
      height: px(HANDLE[1]),
      corner_radii: round(HANDLE[0] / 2.0),
      ..absolute()
   };
   let filled = |look, ground| {
      boxed(Panel {
         ground: Some(ground),
         ..panel(look, Vec::new())
      })
   };
   let mut parts = vec![filled(rest, (UiColor::Muted, ground::BAR))];
   parts.extend(played(progress, line));
   parts.push(filled(handle, color));
   parts
}

/// The hills are in the middle of the bar, the line goes on at both sides.
fn pulse(frame: &Frame, progress: f32) -> Vec<Ui> {
   let width = Sheet::Hill.cell()[0];
   // An odd number, so that there is one in the middle.
   let side = (WIDEST / width / 2.0) as usize + 1;
   let line = |color| {
      let shapes = (0..=2 * side).map(|index| Shape::hill(hill(frame, index.abs_diff(side))));
      let look = ElementStyle {
         inset: EdgeLengths {
            bottom: ZERO,
            left: Some(LengthVal::Fraction(0.5)),
            ..EdgeLengths::default()
         },
         height: FULL,
         margin: edges(0.0, 0.0, 0.0, -(side as f32 + 0.5) * width),
         ..absolute()
      };
      boxed(panel(look, vec![tiles(shapes.collect(), color)]))
   };
   let whole = ElementStyle {
      width: FULL,
      height: FULL,
      ..cut(ElementStyle::default())
   };
   let mut parts = vec![boxed(panel(whole, vec![line((UiColor::Muted, 0.55))]))];
   parts.extend(played(progress, line((GREEN, 1.0))));
   parts
}

/// How high the hill is that is this far away from the middle, from 0 to 1. The bass
/// is in the middle, and the hills on the outside are lower.
fn hill(frame: &Frame, away: usize) -> f32 {
   /// The part of the sound that belongs to each hill, and how high it can be.
   const HILLS: [([usize; 2], f32); 5] =
      [([0, 6], 1.0), ([6, 14], 0.92), ([14, 22], 0.8), ([22, 32], 0.64), ([32, 44], 0.45)];
   // Quieter than this is flat, and louder doesn't get any higher.
   const FROM: f32 = 0.2;
   const TO: f32 = 0.8;
   let Some(&([first, end], highest)) = HILLS.get(away) else {
      return 0.0;
   };
   let bands = &frame.bands[first..end];
   let loudness = bands.iter().sum::<f32>() / bands.len() as f32;
   highest * ((loudness - FROM) / (TO - FROM)).clamp(0.0, 1.0)
}

fn spectrum(frame: &Frame, progress: f32) -> Ui {
   const LOWEST: f32 = 3.0;
   const BELOW: f32 = 2.0;
   const COUNT: usize = 44;
   let bar = |index: usize| {
      let place = (index as f32 + 0.5) / COUNT as f32;
      let look = ElementStyle {
         flex_grow: Some(1.0),
         width: ZERO,
         height: px(LOWEST + (HIGH - BELOW - LOWEST) * loudness(frame, place)),
         corner_radii: round(1.5),
         ..ElementStyle::default()
      };
      let opacity = if place <= progress { 1.0 } else { TO_COME };
      boxed(Panel {
         ground: Some((rainbow(place), opacity)),
         ..panel(look, Vec::new())
      })
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::End),
      column_gap: px(3.0),
      padding: edges(0.0, 0.0, BELOW, 0.0),
      width: FULL,
      height: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, (0..COUNT).map(bar).collect()))
}

/// Between two bands it's something in between.
fn loudness(frame: &Frame, place: f32) -> f32 {
   let band = place * (BANDS - 1) as f32;
   let first = band as usize;
   let [a, b] = [first, (first + 1).min(BANDS - 1)].map(|band| frame.bands[band]);
   a + (b - a) * band.fract()
}

fn rainbow(place: f32) -> UiColor {
   let at = place * (RAINBOW.len() - 1) as f32;
   let first = (at as usize).min(RAINBOW.len() - 2);
   let part = |i: usize| {
      let (a, b) = (RAINBOW[first][i], RAINBOW[first + 1][i]);
      (a + (b - a) * (at - first as f32)).round() as u32
   };
   UiColor::Rgb(part(0) << 16 | part(1) << 8 | part(2))
}
