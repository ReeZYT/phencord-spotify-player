//! Icons for the buttons. Discord has none for shuffle and repeat, so we bring
//! our own and color them to fit the theme.

use std::{
   collections::HashMap,
   sync::{
      LazyLock,
      Mutex,
      PoisonError,
   },
};

use anyhow::Result;
use phencord_backdrop::picture::{
   decode_picture_bytes,
   png_of,
};

use super::{
   cover,
   parts::Glyph,
};

/// Grayscale image, white is opaque and black is transparent.
const fn mask_of(glyph: Glyph) -> &'static [u8] {
   match glyph {
      Glyph::Shuffle => include_bytes!("glyphs/shuffle.png"),
      Glyph::Previous => include_bytes!("glyphs/previous.png"),
      Glyph::Play => include_bytes!("glyphs/play.png"),
      Glyph::Pause => include_bytes!("glyphs/pause.png"),
      Glyph::Next => include_bytes!("glyphs/next.png"),
      Glyph::Repeat => include_bytes!("glyphs/repeat.png"),
      Glyph::RepeatOne => include_bytes!("glyphs/repeat-one.png"),
      Glyph::Volume => include_bytes!("glyphs/volume.png"),
      Glyph::Muted => include_bytes!("glyphs/muted.png"),
   }
}

pub(crate) const fn id(glyph: Glyph) -> &'static str {
   match glyph {
      Glyph::Shuffle => "phencord-glyph-shuffle",
      Glyph::Previous => "phencord-glyph-previous",
      Glyph::Play => "phencord-glyph-play",
      Glyph::Pause => "phencord-glyph-pause",
      Glyph::Next => "phencord-glyph-next",
      Glyph::Repeat => "phencord-glyph-repeat",
      Glyph::RepeatOne => "phencord-glyph-repeat-one",
      Glyph::Volume => "phencord-glyph-volume",
      Glyph::Muted => "phencord-glyph-muted",
   }
}

/// PNG of the icon in the color `0xRRGGBBAA`.
fn paint(glyph: Glyph, rgba: u32) -> Result<Vec<u8>> {
   let mask = decode_picture_bytes(mask_of(glyph))?;
   let [r, g, b, a] = rgba.to_be_bytes();
   let tinted: Vec<u8> = mask
      .rgba
      .as_chunks::<4>()
      .0
      .iter()
      .flat_map(|p| [r, g, b, (u16::from(p[0]) * u16::from(a) / 255) as u8])
      .collect();
   png_of(&tinted, [mask.width, mask.height])
}

/// Files we already wrote, `None` if that failed.
type Files = HashMap<(Glyph, u32), Option<String>>;

/// Path of the icon in the color `0xRRGGBBAA`, created on first use.
pub(crate) fn file(glyph: Glyph, rgba: u32) -> Option<String> {
   static FILES: LazyLock<Mutex<Files>> = LazyLock::new(Mutex::default);
   FILES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .entry((glyph, rgba))
      .or_insert_with(|| {
         let path = cover::dir()?.join(format!("{}-{rgba:08x}.png", id(glyph)));
         let written = paint(glyph, rgba).and_then(|png| cover::write(&path, &png));
         if let Err(e) = written {
            log::warn!("spotify player: could not write {}: {e:#}", id(glyph));
            return None;
         }
         path.to_str().map(str::to_owned)
      })
      .clone()
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn colors_every_icon() {
      for glyph in [
         Glyph::Shuffle,
         Glyph::Previous,
         Glyph::Play,
         Glyph::Pause,
         Glyph::Next,
         Glyph::Repeat,
         Glyph::RepeatOne,
         Glyph::Volume,
         Glyph::Muted,
      ] {
         let picture = decode_picture_bytes(&paint(glyph, 0x1ED7_60FF).unwrap()).unwrap();
         assert_eq!((picture.width, picture.height), (36, 36));
         assert_eq!(picture.rgba[3], 0, "{glyph:?} should have a transparent corner");
         let solid = picture.rgba.as_chunks::<4>().0.iter().filter(|p| p[3] == 255);
         let solid: Vec<_> = solid.collect();
         assert!(solid.len() > 40, "{glyph:?} is almost empty");
         assert!(solid.iter().all(|p| p[..3] == [0x1E, 0xD7, 0x60]));
      }
   }
}
