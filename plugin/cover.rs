//! The picture of the album, small and without Spotify's frame.

use std::{
   fs,
   hash::{
      DefaultHasher,
      Hash as _,
      Hasher as _,
   },
   path::{
      Path,
      PathBuf,
   },
};

use anyhow::{
   Context as _,
   Result,
   ensure,
};
use phencord_backdrop::picture::{
   DecodedImage,
   decode_picture_bytes,
   png_of,
};
use phencord_common::PhencordPaths;

/// Twice as large as it shows, for sharp screens.
const SIDE: u32 = 96;
/// Spotify gives Windows a square of this side, with bars to the left and the
/// right of the album and its own name below.
const FRAMED_SIDE: u32 = 300;
const BARS: std::ops::RangeInclusive<u32> = 30..=36;
const PREFIX: &str = "cover-";

pub(super) fn dir() -> Option<PathBuf> {
   Some(
      PhencordPaths::resolve()
         .ok()?
         .cache_dir
         .join("spotify-player"),
   )
}

/// Pictures of earlier evenings.
pub(super) fn sweep(dir: &Path) {
   for file in fs::read_dir(dir).into_iter().flatten().flatten() {
      if file.file_name().to_string_lossy().starts_with(PREFIX) {
         let _ = fs::remove_file(file.path());
      }
   }
}

/// Keeps the picture in `dir` and says where. The same picture has the same
/// file.
pub(super) fn store(dir: &Path, bytes: &[u8]) -> Result<String> {
   let mut hash = DefaultHasher::new();
   bytes.hash(&mut hash);
   let path = dir.join(format!("{PREFIX}{:016x}.png", hash.finish()));
   if !path.is_file() {
      let picture = decode_picture_bytes(bytes)?;
      let small = shrink(&picture, frame(&picture));
      write(&path, &png_of(&small, [SIDE, SIDE])?)?;
   }
   Ok(path.to_str().context("the folder has no plain name")?.to_owned())
}

/// Under another name first, Discord must not see half a picture.
pub(super) fn write(path: &Path, bytes: &[u8]) -> Result<()> {
   let dir = path.parent().context("no folder")?;
   fs::create_dir_all(dir)?;
   let half = path.with_extension("tmp");
   fs::write(&half, bytes)?;
   fs::rename(&half, path)?;
   ensure!(path.is_file(), "the picture is gone");
   Ok(())
}

/// Left, top and side of the part that shows the album.
fn frame(picture: &DecodedImage) -> [u32; 3] {
   let (w, h) = (picture.width, picture.height);
   if (w, h) == (FRAMED_SIDE, FRAMED_SIDE) {
      let first = pixel(picture, 0, 0);
      let is_bar = |x: u32| (0..h).all(|y| is_like(pixel(picture, x, y), first));
      let left = (0..w).take_while(|&x| is_bar(x)).count() as u32;
      let right = (0..w).rev().take_while(|&x| is_bar(x)).count() as u32;
      if BARS.contains(&left) && BARS.contains(&right) {
         return [left, 0, w - left - right];
      }
   }
   let side = w.min(h);
   [(w - side) / 2, (h - side) / 2, side]
}

fn pixel(picture: &DecodedImage, x: u32, y: u32) -> [u8; 4] {
   let at = (y as usize * picture.width as usize + x as usize) * 4;
   std::array::from_fn(|i| picture.rgba[at + i])
}

fn is_like(a: [u8; 4], b: [u8; 4]) -> bool {
   (a[3] < 8 && b[3] < 8) || a.iter().zip(b).all(|(&a, b)| a.abs_diff(b) <= 6)
}

/// Every pixel is the mean of those it stands for.
fn shrink(picture: &DecodedImage, [left, top, side]: [u32; 3]) -> Vec<u8> {
   let span = |i: u32| {
      let from = i * side / SIDE;
      from..((i + 1) * side).div_ceil(SIDE).max(from + 1).min(side)
   };
   let mut out = Vec::with_capacity((SIDE * SIDE * 4) as usize);
   for y in 0..SIDE {
      for x in 0..SIDE {
         let mut sum = [0u32; 4];
         let mut count = 0;
         for sy in span(y) {
            for sx in span(x) {
               let p = pixel(picture, left + sx, top + sy);
               for (sum, part) in sum.iter_mut().zip(p) {
                  *sum += u32::from(part);
               }
               count += 1;
            }
         }
         out.extend(sum.map(|s| (s / count) as u8));
      }
   }
   out
}

#[cfg(test)]
mod tests {
   use super::*;

   fn picture(side: u32, color: impl Fn(u32, u32) -> [u8; 4]) -> DecodedImage {
      let rgba = (0..side)
         .flat_map(|y| (0..side).map(move |x| (x, y)))
         .flat_map(|(x, y)| color(x, y))
         .collect();
      DecodedImage {
         width: side,
         height: side,
         rgba,
      }
   }

   #[test]
   fn spotifys_frame_is_cut_off() {
      let framed = |x: u32, y: u32| {
         if (33..267).contains(&x) && y < 234 {
            [200, (x % 200) as u8, (y % 200) as u8, 255]
         } else if (100..200).contains(&x) && y > 250 {
            [255, 255, 255, 255]
         } else {
            [0, 0, 0, 0]
         }
      };
      assert_eq!(frame(&picture(300, framed)), [33, 0, 234]);
      let plain = picture(300, |x, y| [x as u8, y as u8, 9, 255]);
      assert_eq!(frame(&plain), [0, 0, 300]);
      let white = picture(300, |_, _| [255; 4]);
      assert_eq!(frame(&white), [0, 0, 300]);
      let small = picture(64, framed);
      assert_eq!(frame(&small), [0, 0, 64]);
   }

   #[test]
   fn a_picture_that_is_wider_than_high_shows_its_middle() {
      let wide = DecodedImage {
         width:  40,
         height: 20,
         rgba:   vec![7; 40 * 20 * 4],
      };
      assert_eq!(frame(&wide), [10, 0, 20]);
      assert_eq!(shrink(&wide, [10, 0, 20]), vec![7; (SIDE * SIDE * 4) as usize]);
   }

   #[test]
   fn the_same_picture_is_kept_once_and_swept_later() {
      let dir = std::env::temp_dir().join(format!("phencord-covers-{}", std::process::id()));
      let _ = fs::remove_dir_all(&dir);
      let half = picture(200, |x, _| if x < 100 { [255, 0, 0, 255] } else { [0, 0, 255, 255] });
      let png = png_of(&half.rgba, [200, 200]).unwrap();
      let path = store(&dir, &png).unwrap();
      assert_eq!(store(&dir, &png).unwrap(), path);
      let small = decode_picture_bytes(&fs::read(&path).unwrap()).unwrap();
      assert_eq!((small.width, small.height), (SIDE, SIDE));
      assert_eq!(pixel(&small, 3, 40), [255, 0, 0, 255]);
      assert_eq!(pixel(&small, 90, 40), [0, 0, 255, 255]);
      fs::write(dir.join("glyph-play.png"), b"stays").unwrap();
      sweep(&dir);
      let left: Vec<_> = fs::read_dir(&dir)
         .unwrap()
         .map(|f| f.unwrap().file_name())
         .collect();
      assert_eq!(left, ["glyph-play.png"]);
      assert!(store(&dir, b"no picture").is_err());
      let _ = fs::remove_dir_all(&dir);
   }
}
