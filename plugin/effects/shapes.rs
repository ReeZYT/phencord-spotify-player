//! Paints the curved lines of the effects. Discord can only draw boxes for us, so
//! these are pictures like the ones in `glyphs`.
//!
//! Discord puts every picture on whole pixels, so moving one always looks jerky.
//! That's why the pictures stay where they are, and there is one for every step of
//! the movement. All of them are in one large picture, a [`Sheet`]. That way they
//! are loaded together, and nothing blinks when the next one is shown.

use std::{
   collections::HashMap,
   f32::consts::TAU,
   sync::{
      LazyLock,
      Mutex,
      PoisonError,
   },
};

use anyhow::Result;
use phencord_backdrop::picture::png_of;

use super::super::cover;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Sheet {
   /// One hill and one valley. They move to the left from column to column, and get
   /// higher from row to row. The lower half is the same with a round start.
   Wave,
   /// A line with one hill in the middle. It gets higher from cell to cell.
   Hill,
}

/// One small picture of a sheet. Next to each other they make one long line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shape {
   pub(crate) sheet: Sheet,
   /// Column and row.
   pub(crate) cell:  [usize; 2],
}

/// Distance between the flat line and the bottom of a hill's picture.
pub(in super::super) const BELOW: f32 = 4.0;
/// How thick all lines are.
pub(in super::super) const LINE: f32 = 2.5;
/// How far the wave goes up and down at most.
const SWING: f32 = 2.6;
/// How high the highest hill is.
const HILL: f32 = 21.0;
/// How much of the color is in a hill, right below its top.
const FILL: f32 = 0.35;
/// Pixels for each unit of length, for sharp lines on large screens.
const DENSITY: f32 = 2.0;
/// Between two points of a line while it's painted.
const BETWEEN: f32 = 0.2;

const STEPS: usize = 72;
const SWINGS: usize = 9;

impl Sheet {
   /// Width and height of one cell. Multiples of 4 are whole pixels on almost every
   /// screen, even if Windows makes everything a bit larger.
   pub(crate) const fn cell(self) -> [f32; 2] {
      match self {
         Self::Wave => [24.0, 12.0],
         Self::Hill => [32.0, 28.0],
      }
   }

   /// Columns and rows.
   pub(crate) const fn cells(self) -> [usize; 2] {
      match self {
         Self::Wave => [STEPS, 2 * SWINGS],
         Self::Hill => [8, 10],
      }
   }

   pub(crate) const fn id(self) -> &'static str {
      match self {
         Self::Wave => "phencord-sheet-wave",
         Self::Hill => "phencord-sheet-hill",
      }
   }
}

impl Shape {
   /// Both values are from 0 to 1. `phase` is how far it has moved.
   pub(in super::super) fn wave(swing: f32, phase: f32, is_start: bool) -> Self {
      let row = (swing * (SWINGS - 1) as f32).round() as usize;
      Self {
         sheet: Sheet::Wave,
         cell:  [(phase * STEPS as f32).round() as usize % STEPS, row + if is_start { SWINGS } else { 0 }],
      }
   }

   /// `height` is from 0 to 1.
   pub(in super::super) fn hill(height: f32) -> Self {
      let [columns, rows] = Sheet::Hill.cells();
      let index = (height * (columns * rows - 1) as f32).round() as usize;
      Self {
         sheet: Sheet::Hill,
         cell:  [index % columns, index / columns],
      }
   }

   /// How far the line is below the top of the cell at `x`.
   fn line(self, x: f32) -> f32 {
      let [column, row] = self.cell;
      let [width, height] = self.sheet.cell();
      match self.sheet {
         Sheet::Wave => {
            let swing = SWING * (row % SWINGS) as f32 / (SWINGS - 1) as f32;
            height / 2.0 - swing * (TAU * (x / width + column as f32 / STEPS as f32)).sin()
         },
         Sheet::Hill => {
            let [columns, rows] = self.sheet.cells();
            let part = (row * columns + column) as f32 / (columns * rows - 1) as f32;
            // Flat at both ends, so that the next one can go on from there.
            height - BELOW - HILL * part * (0.5 - 0.5 * (TAU * x / width).cos())
         },
      }
   }

   /// Where the line begins, the end of it is round.
   fn start(self) -> f32 {
      if self.sheet == Sheet::Wave && self.cell[1] >= SWINGS { LINE / 2.0 } else { f32::MIN }
   }

   /// Points that are close together on the line. The first one is `2.0 * LINE` before
   /// the cell, and the last one is after it.
   fn points(self) -> Vec<[f32; 2]> {
      let count = ((self.sheet.cell()[0] + 4.0 * LINE) / BETWEEN) as usize;
      (0..count)
         .map(|i| (i as f32 * BETWEEN - 2.0 * LINE).max(self.start()))
         .map(|x| [x, self.line(x)])
         .collect()
   }
}

/// How much of the pixel at this place is covered, from 0 to 1.
fn cover(shape: Shape, points: &[[f32; 2]], [x, y]: [f32; 2]) -> f32 {
   let [first, last] = [x + LINE, x + 3.0 * LINE].map(|x| (x / BETWEEN) as usize);
   let squares = points[first..=last].iter().map(|point| (point[0] - x).powi(2) + (point[1] - y).powi(2));
   let away = squares.fold(f32::MAX, f32::min).sqrt();
   let stroke = ((LINE / 2.0 - away) * DENSITY + 0.5).clamp(0.0, 1.0);
   if shape.sheet == Sheet::Wave || y < shape.line(x) {
      return stroke;
   }
   // Fades out toward the flat line.
   let [width, height] = shape.sheet.cell();
   let (above, top) = (height - BELOW - y, height - BELOW - shape.line(width / 2.0));
   stroke.max(FILL * (above / top.max(LINE)).clamp(0.0, 1.0))
}

/// PNG of the sheet in the color `0xRRGGBBAA`.
fn paint(sheet: Sheet, rgba: u32) -> Result<Vec<u8>> {
   let [r, g, b, a] = rgba.to_be_bytes();
   let [columns, rows] = sheet.cells();
   let [width, height] = sheet.cell().map(|length| (length * DENSITY) as usize);
   let place = |i: usize| (i as f32 + 0.5) / DENSITY;
   let mut pixels = [r, g, b, 0].repeat(columns * width * rows * height);
   for (row, column) in (0..rows).flat_map(|row| (0..columns).map(move |column| (row, column))) {
      let shape = Shape {
         sheet,
         cell: [column, row],
      };
      let points = shape.points();
      for (y, x) in (0..height).flat_map(|y| (0..width).map(move |x| (y, x))) {
         let covered = cover(shape, &points, [place(x), place(y)]);
         let pixel = (row * height + y) * columns * width + column * width + x;
         pixels[4 * pixel + 3] = (f32::from(a) * covered).round() as u8;
      }
   }
   png_of(&pixels, [columns * width, rows * height].map(|side| side as u32))
}

/// Files we already wrote, `None` if that failed.
type Files = HashMap<(Sheet, u32), Option<String>>;

/// Path of the sheet in the color `0xRRGGBBAA`, created on first use.
pub(crate) fn file(sheet: Sheet, rgba: u32) -> Option<String> {
   static FILES: LazyLock<Mutex<Files>> = LazyLock::new(Mutex::default);
   FILES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .entry((sheet, rgba))
      .or_insert_with(|| {
         let path = cover::dir()?.join(format!("{}-{rgba:08x}.png", sheet.id()));
         let written = paint(sheet, rgba).and_then(|png| cover::write(&path, &png));
         if let Err(e) = written {
            log::warn!("spotify player: could not write {}: {e:#}", sheet.id());
            return None;
         }
         path.to_str().map(str::to_owned)
      })
      .clone()
}

#[cfg(test)]
mod tests {
   use phencord_backdrop::picture::decode_picture_bytes;

   use super::*;

   #[test]
   fn cells_fit_next_to_each_other() {
      let steps = [0.0, 0.3, 0.7, 1.0];
      let hills = steps.map(Shape::hill);
      let waves = steps.map(|step| Shape::wave(1.0, step, false));
      for shape in hills.into_iter().chain(waves) {
         let end = shape.sheet.cell()[0];
         assert!((shape.line(0.0) - shape.line(end)).abs() < 0.01, "{shape:?}");
      }
      assert!(hills.iter().all(|hill| hill.line(0.0) == Sheet::Hill.cell()[1] - BELOW));
   }

   #[test]
   fn every_step_is_smaller_than_a_pixel() {
      let highest = |hill: Shape| hill.line(Sheet::Hill.cell()[0] / 2.0);
      let hills: Vec<_> = (0..80).map(|i| highest(Shape::hill(i as f32 / 79.0))).collect();
      assert!(hills.windows(2).all(|two| (0.1..0.5).contains(&(two[0] - two[1]))));
      let waves: Vec<_> = (0..=STEPS).map(|i| Shape::wave(1.0, i as f32 / STEPS as f32, false)).collect();
      assert!(waves.windows(2).all(|two| (two[0].line(5.0) - two[1].line(5.0)).abs() < 0.3));
      assert_eq!(waves[0], waves[STEPS], "it starts again without a jump");
   }

   #[test]
   fn paints_every_cell_in_the_right_color() {
      let sheet = decode_picture_bytes(&paint(Sheet::Hill, 0x1ED7_60FF).unwrap()).unwrap();
      assert_eq!((sheet.width, sheet.height), (8 * 64, 10 * 56));
      let pixels = sheet.rgba.as_chunks::<4>().0;
      let covered = |[column, row]: [usize; 2]| {
         let all = (0..56).flat_map(|y| (0..64).map(move |x| (y, x)));
         all.filter(|(y, x)| pixels[(row * 56 + y) * 8 * 64 + column * 64 + x][3] > 0).count()
      };
      let [low, middle, high] = [0.0, 0.5, 1.0].map(|height| covered(Shape::hill(height).cell));
      assert!(0 < low && low < middle && middle < high, "{low} {middle} {high}");
      assert!(pixels.iter().filter(|p| p[3] == 255).all(|p| p[..3] == [0x1E, 0xD7, 0x60]));
   }
}
