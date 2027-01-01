//! Changes the description of a playlist, who can see it, and its cover.

use std::{
   path::Path,
   thread,
};

use base64::{
   Engine as _,
   engine::general_purpose::STANDARD,
};
use image::{
   DynamicImage,
   codecs::jpeg::JpegEncoder,
   imageops::FilterType,
};
use phencord_backdrop::picture::decode_picture_bytes;

use super::{
   super::{
      language::say,
      pictures,
   },
   Job,
   List,
   Shelf,
   Step,
   edit::explain,
   shared,
   shelf::Notice,
   web::{
      Problem,
      Web,
   },
   worker::change,
};

/// The most that Spotify takes.
const MAX_LETTERS: usize = 300;
const MAX_COVER_BYTES: usize = 256 * 1024;
const MAX_FILE_BYTES: u64 = 32 * 1024 * 1024;
const COVER_SIDE: u32 = 640;

/// What somebody has changed so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Details {
   pub(in super::super) about:     String,
   pub(in super::super) is_public: bool,
}

impl Details {
   pub(super) fn new(list: &List) -> Self {
      Self {
         about:     list.about.clone(),
         is_public: list.is_public.unwrap_or(false),
      }
   }
}

impl Shelf {
   pub(super) fn details(&self) -> Option<&Details> {
      match &self.dialog.as_ref()?.step {
         Step::Details(details) => Some(details),
         _ => None,
      }
   }

   pub(super) fn details_mut(&mut self) -> Option<&mut Details> {
      match &mut self.dialog.as_mut()?.step {
         Step::Details(details) => Some(details),
         _ => None,
      }
   }
}

pub(in super::super) fn choose_visibility(is_public: bool) {
   if let Some(details) = shared().shelf.as_mut().and_then(Shelf::details_mut) {
      details.is_public = is_public;
   }
}

/// Closes the window and tells Spotify what is different.
pub(in super::super) fn save_details() {
   let mut shared = shared();
   let Some(dialog) = shared.shelf.as_mut().and_then(|shelf| shelf.dialog.take()) else {
      return;
   };
   let (list, Step::Details(details)) = (dialog.list, dialog.step) else {
      return;
   };
   let about: String = details.about.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(MAX_LETTERS).collect();
   if about != list.about || Some(details.is_public) != list.is_public {
      shared.add(Job::Describe {
         list,
         about,
         is_public: details.is_public,
      });
   }
}

/// Asks for a picture, and makes it the cover of the playlist that has the window open.
pub(in super::super) fn paint() {
   let list = {
      let shared = shared();
      let shelf = shared.shelf.as_ref().filter(|shelf| shelf.details().is_some());
      shelf.and_then(|shelf| shelf.dialog.as_ref()).map(|dialog| dialog.list.clone())
   };
   let Some(list) = list else {
      return;
   };
   // Windows' own window for this waits until somebody has chosen something.
   let ask = move || {
      if let Some(file) = pictures::choose(say("Choose a picture")) {
         let mut shared = shared();
         if shared.is_open {
            shared.add(Job::Paint { list, file });
         }
      }
   };
   if let Err(e) = thread::Builder::new().name("spotify-pictures".to_owned()).spawn(ask) {
      log::warn!("spotify player: could not ask for a picture: {e}");
   }
}

pub(super) fn describe(generation: u64, own: &mut Web, list: &List, about: &str, is_public: bool) {
   let result = own.describe(list, about, is_public);
   change(generation, |shelf| {
      let text = match result {
         Ok(()) => {
            shelf.change_list(list, |list| {
               about.clone_into(&mut list.about);
               list.is_public = Some(is_public);
            });
            say("Playlist changed").to_owned()
         },
         Err(problem) => explain(&problem),
      };
      shelf.notice = Some(Notice::new(text));
   });
}

pub(super) fn send_cover(generation: u64, own: &mut Web, list: &List, file: &Path) {
   let text = match cover_of(file) {
      Err(why) => {
         log::info!("spotify player: can't use this picture: {why:#}");
         "This picture can't be used, try another one".to_owned()
      },
      Ok(picture) => {
         match own.paint(list, &picture) {
            Ok(url) => {
               change(generation, |shelf| {
                  if let Some(url) = &url {
                     shelf.change_list(list, |list| list.cover_url = Some(url.clone()));
                  }
               });
               "Cover changed, Spotify sometimes needs a minute for it".to_owned()
            },
            // The older permission didn't have this.
            Err(Problem::NotAllowed) => "Sign out and in again in your profile, then you can change covers".to_owned(),
            Err(problem) => explain(&problem),
         }
      },
   };
   change(generation, |shelf| shelf.notice = Some(Notice::new(text)));
}

/// The middle of the picture, as a small JPEG in Base64 like Spotify wants it.
fn cover_of(file: &Path) -> anyhow::Result<String> {
   anyhow::ensure!(std::fs::metadata(file)?.len() <= MAX_FILE_BYTES, "the file is too large");
   let picture = decode_picture_bytes(&std::fs::read(file)?)?;
   let picture = image::RgbaImage::from_raw(picture.width, picture.height, picture.rgba);
   let picture = DynamicImage::ImageRgba8(picture.ok_or_else(|| anyhow::anyhow!("it has another size"))?);
   let side = picture.width().min(picture.height());
   let (left, top) = ((picture.width() - side) / 2, (picture.height() - side) / 2);
   let mut square = picture.crop_imm(left, top, side, side);
   if side > COVER_SIDE {
      square = square.resize_exact(COVER_SIDE, COVER_SIDE, FilterType::Triangle);
   }
   let square = on_black(&square.to_rgba8());
   for quality in [90, 75, 60, 40] {
      let mut bytes = Vec::new();
      JpegEncoder::new_with_quality(&mut bytes, quality).encode_image(&square)?;
      let text = STANDARD.encode(&bytes);
      if text.len() <= MAX_COVER_BYTES {
         return Ok(text);
      }
   }
   anyhow::bail!("it's still too large")
}

/// A JPEG can't be transparent.
fn on_black(picture: &image::RgbaImage) -> image::RgbImage {
   image::RgbImage::from_fn(picture.width(), picture.height(), |x, y| {
      let [r, g, b, a] = picture.get_pixel(x, y).0;
      image::Rgb([r, g, b].map(|part| (u16::from(part) * u16::from(a) / 255) as u8))
   })
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn makes_a_cover_out_of_any_picture() {
      let folder = std::env::temp_dir().join("phencord-spotify-cover");
      std::fs::create_dir_all(&folder).unwrap();
      let file = folder.join("wide.png");
      // Noise is the worst that a JPEG can get.
      let mut seed = 7_u32;
      let noise = image::RgbaImage::from_fn(1500, 900, |_, _| {
         seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
         image::Rgba((seed | 0xFF).to_be_bytes())
      });
      noise.save(&file).unwrap();
      let text = cover_of(&file).unwrap();
      assert!(text.len() <= MAX_COVER_BYTES);
      let cover = image::load_from_memory(&STANDARD.decode(text).unwrap()).unwrap();
      assert_eq!((cover.width(), cover.height()), (COVER_SIDE, COVER_SIDE));
      std::fs::write(&file, "no picture").unwrap();
      assert!(cover_of(&file).is_err());
      std::fs::remove_dir_all(folder).unwrap();
   }
}
