//! Saves album covers as small PNGs, because Discord can only show images from
//! files. The song that plays also gets a large one and its glow for the big
//! player.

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

use super::glow;

/// Twice the size it's shown at, for high-DPI screens.
const SIDE: u32 = 96;
/// For the large one, Spotify's covers have 640.
const LARGE: u32 = 560;
/// For the home page and the head of a list.
const CARD: u32 = 256;
/// Spotify gives Windows a 300x300 image with the cover in the middle, empty bars
/// left and right of it and its logo below. [`cover_area`] cuts that off.
const FRAMED_SIDE: u32 = 300;
const BAR_WIDTH: std::ops::RangeInclusive<u32> = 30..=36;
const PREFIX: &str = "cover-";

pub(super) fn dir() -> Option<PathBuf> {
   Some(
      PhencordPaths::resolve()
         .ok()?
         .cache_dir
         .join("spotify-player"),
   )
}

/// Deletes the covers of the last session.
pub(super) fn remove_old(dir: &Path) {
   for file in fs::read_dir(dir).into_iter().flatten().flatten() {
      if file.file_name().to_string_lossy().starts_with(PREFIX) {
         let _ = fs::remove_file(file.path());
      }
   }
}

/// What's around the actual cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Frame {
   None,
   /// The bars and the logo that Spotify adds for Windows.
   Spotify,
}

/// Saves the cover in `dir`, also a larger [`card`], and returns its path. The name is a hash of the
/// image, so every cover is only saved once.
pub(super) fn save(dir: &Path, bytes: &[u8], frame: Frame) -> Result<String> {
   let path = path_for(dir, bytes)?;
   let card = card(&path);
   if ![&path, &card].iter().all(|path| Path::new(path).is_file()) {
      let picture = decode_picture_bytes(bytes)?;
      let area = cover_area(&picture, frame);
      let side = area[2].min(CARD);
      write(Path::new(&card), &png_of(&shrink(&picture, area, side), [side, side])?)?;
      write_small(&path, &picture, area)?;
   }
   Ok(path)
}

/// The same for the song that plays, with a [`large`] one and its [`glow`].
pub(super) fn save_playing(dir: &Path, bytes: &[u8], frame: Frame) -> Result<String> {
   let path = path_for(dir, bytes)?;
   let (large, glow) = (large(&path), glow(&path));
   if ![&path, &large, &glow].iter().all(|path| Path::new(path).is_file()) {
      let picture = decode_picture_bytes(bytes)?;
      let area = cover_area(&picture, frame);
      let side = area[2].min(LARGE);
      write(Path::new(&large), &png_of(&shrink(&picture, area, side), [side, side])?)?;
      let colors = shrink(&picture, area, glow::COLORS);
      write(Path::new(&glow), &png_of(&glow::draw(&colors), [glow::SIDE, glow::SIDE])?)?;
      // The last one, because the others are only looked for if it's there.
      write_small(&path, &picture, area)?;
   }
   Ok(path)
}

/// Path of the version for the home page.
pub(super) fn card(path: &str) -> String {
   path.replace(".png", "-card.png")
}

/// Path of the large version of the song's cover.
pub(super) fn large(path: &str) -> String {
   path.replace(".png", "-large.png")
}

/// Path of the colors of the song's cover, see `glow`.
pub(super) fn glow(path: &str) -> String {
   path.replace(".png", "-glow.png")
}

/// The middle of a picture as a PNG with this many pixels at each side, or fewer if it's
/// smaller.
pub(crate) fn square(bytes: &[u8], side: u32) -> Result<Vec<u8>> {
   let picture = decode_picture_bytes(bytes)?;
   let area = cover_area(&picture, Frame::None);
   let side = area[2].min(side);
   png_of(&shrink(&picture, area, side), [side, side])
}

fn path_for(dir: &Path, bytes: &[u8]) -> Result<String> {
   let mut hash = DefaultHasher::new();
   bytes.hash(&mut hash);
   let path = dir.join(format!("{PREFIX}{:016x}.png", hash.finish()));
   Ok(path.to_str().context("path is not UTF-8")?.to_owned())
}

fn write_small(path: &str, picture: &DecodedImage, area: [u32; 3]) -> Result<()> {
   write(Path::new(path), &png_of(&shrink(picture, area, SIDE), [SIDE, SIDE])?)
}

/// Writes to a temporary file first, so Discord never loads half an image.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> Result<()> {
   let dir = path.parent().context("path has no folder")?;
   fs::create_dir_all(dir)?;
   let temp = path.with_extension("tmp");
   fs::write(&temp, bytes)?;
   fs::rename(&temp, path)?;
   ensure!(path.is_file(), "file is missing after writing it");
   Ok(())
}

/// Left, top and size of the square with the actual cover.
fn cover_area(picture: &DecodedImage, frame: Frame) -> [u32; 3] {
   let (w, h) = (picture.width, picture.height);
   if frame == Frame::Spotify && (w, h) == (FRAMED_SIDE, FRAMED_SIDE) {
      let first = pixel(picture, 0, 0);
      let is_bar = |x: u32| (0..h).all(|y| is_similar(pixel(picture, x, y), first));
      let left = (0..w).take_while(|&x| is_bar(x)).count() as u32;
      let right = (0..w).rev().take_while(|&x| is_bar(x)).count() as u32;
      if BAR_WIDTH.contains(&left) && BAR_WIDTH.contains(&right) {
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

fn is_similar(a: [u8; 4], b: [u8; 4]) -> bool {
   (a[3] < 8 && b[3] < 8) || a.iter().zip(b).all(|(&a, b)| a.abs_diff(b) <= 6)
}

/// Scales the area down to `size`, each pixel is the average of the ones it
/// covers.
fn shrink(picture: &DecodedImage, [left, top, side]: [u32; 3], size: u32) -> Vec<u8> {
   let span = |i: u32| {
      let from = i * side / size;
      from..((i + 1) * side).div_ceil(size).max(from + 1).min(side)
   };
   let mut out = Vec::with_capacity((size * size * 4) as usize);
   for y in 0..size {
      for x in 0..size {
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
   fn cuts_off_spotifys_frame() {
      let framed = |x: u32, y: u32| {
         if (33..267).contains(&x) && y < 234 {
            [200, (x % 200) as u8, (y % 200) as u8, 255]
         } else if (100..200).contains(&x) && y > 250 {
            [255, 255, 255, 255]
         } else {
            [0, 0, 0, 0]
         }
      };
      assert_eq!(cover_area(&picture(300, framed), Frame::Spotify), [33, 0, 234]);
      let plain = picture(300, |x, y| [x as u8, y as u8, 9, 255]);
      assert_eq!(cover_area(&plain, Frame::Spotify), [0, 0, 300]);
      let white = picture(300, |_, _| [255; 4]);
      assert_eq!(cover_area(&white, Frame::Spotify), [0, 0, 300]);
      let small = picture(64, framed);
      assert_eq!(cover_area(&small, Frame::Spotify), [0, 0, 64]);
      assert_eq!(cover_area(&picture(300, framed), Frame::None), [0, 0, 300]);
   }

   #[test]
   fn takes_the_middle_of_wide_images() {
      let wide = DecodedImage {
         width:  40,
         height: 20,
         rgba:   vec![7; 40 * 20 * 4],
      };
      assert_eq!(cover_area(&wide, Frame::None), [10, 0, 20]);
      assert_eq!(shrink(&wide, [10, 0, 20], SIDE), vec![7; (SIDE * SIDE * 4) as usize]);
   }

   #[test]
   fn saves_a_cover_once_and_removes_it_later() {
      let dir = std::env::temp_dir().join(format!("phencord-covers-{}", std::process::id()));
      let _ = fs::remove_dir_all(&dir);
      let half = picture(200, |x, _| if x < 100 { [255, 0, 0, 255] } else { [0, 0, 255, 255] });
      let png = png_of(&half.rgba, [200, 200]).unwrap();
      let path = save(&dir, &png, Frame::None).unwrap();
      assert_eq!(save(&dir, &png, Frame::None).unwrap(), path);
      let small = decode_picture_bytes(&fs::read(&path).unwrap()).unwrap();
      assert_eq!((small.width, small.height), (SIDE, SIDE));
      assert_eq!(pixel(&small, 3, 40), [255, 0, 0, 255]);
      assert_eq!(pixel(&small, 90, 40), [0, 0, 255, 255]);
      // Even if the small one was saved for a list before.
      assert_eq!(save_playing(&dir, &png, Frame::None).unwrap(), path);
      let sides = [card(&path), large(&path), glow(&path)].map(|path| {
         decode_picture_bytes(&fs::read(path).unwrap()).unwrap().width
      });
      assert_eq!(sides, [200, 200, glow::SIDE]);
      fs::write(dir.join("glyph-play.png"), b"stays").unwrap();
      remove_old(&dir);
      let left: Vec<_> = fs::read_dir(&dir)
         .unwrap()
         .map(|f| f.unwrap().file_name())
         .collect();
      assert_eq!(left, ["glyph-play.png"]);
      assert!(save(&dir, b"no picture", Frame::None).is_err());
      let _ = fs::remove_dir_all(&dir);
   }
}
