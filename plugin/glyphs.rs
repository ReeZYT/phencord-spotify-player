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
      Glyph::SmartShuffle => include_bytes!("glyphs/smart-shuffle.png"),
      Glyph::Previous => include_bytes!("glyphs/previous.png"),
      Glyph::Play => include_bytes!("glyphs/play.png"),
      Glyph::Pause => include_bytes!("glyphs/pause.png"),
      Glyph::Next => include_bytes!("glyphs/next.png"),
      Glyph::Repeat => include_bytes!("glyphs/repeat.png"),
      Glyph::RepeatOne => include_bytes!("glyphs/repeat-one.png"),
      Glyph::Volume => include_bytes!("glyphs/volume.png"),
      Glyph::Muted => include_bytes!("glyphs/muted.png"),
      Glyph::Devices => include_bytes!("glyphs/devices.png"),
      Glyph::Computer => include_bytes!("glyphs/computer.png"),
      Glyph::Phone => include_bytes!("glyphs/phone.png"),
      Glyph::Speaker => include_bytes!("glyphs/speaker.png"),
      Glyph::Expand => include_bytes!("glyphs/expand.png"),
      Glyph::Plus => include_bytes!("glyphs/plus.png"),
      Glyph::PlusCircle => include_bytes!("glyphs/plus-circle.png"),
      Glyph::CheckCircle => include_bytes!("glyphs/check-circle.png"),
      Glyph::Circle => include_bytes!("glyphs/circle.png"),
      Glyph::Search => include_bytes!("glyphs/search.png"),
      Glyph::Clock => include_bytes!("glyphs/clock.png"),
      Glyph::Heart => include_bytes!("glyphs/heart.png"),
      Glyph::HeartLine => include_bytes!("glyphs/heart-line.png"),
      Glyph::Dots => include_bytes!("glyphs/dots.png"),
      Glyph::Playing => include_bytes!("glyphs/playing.png"),
      Glyph::Lyrics => include_bytes!("glyphs/lyrics.png"),
      Glyph::Queue => include_bytes!("glyphs/queue.png"),
      Glyph::Info => include_bytes!("glyphs/info.png"),
      Glyph::Minus => include_bytes!("glyphs/minus.png"),
      Glyph::Person => include_bytes!("glyphs/person.png"),
      Glyph::Disc => include_bytes!("glyphs/disc.png"),
      Glyph::Home => include_bytes!("glyphs/home.png"),
      Glyph::Friends => include_bytes!("glyphs/friends.png"),
      Glyph::Headphones => include_bytes!("glyphs/headphones.png"),
      Glyph::Cross => include_bytes!("glyphs/cross.png"),
      Glyph::Link => include_bytes!("glyphs/link.png"),
      Glyph::Sort => include_bytes!("glyphs/sort.png"),
      Glyph::ArrowUp => include_bytes!("glyphs/arrow-up.png"),
      Glyph::ArrowDown => include_bytes!("glyphs/arrow-down.png"),
      Glyph::ToTop => include_bytes!("glyphs/to-top.png"),
      Glyph::ToEnd => include_bytes!("glyphs/to-end.png"),
      Glyph::Pencil => include_bytes!("glyphs/pencil.png"),
      Glyph::Trash => include_bytes!("glyphs/trash.png"),
      Glyph::Grip => include_bytes!("glyphs/grip.png"),
      Glyph::Radio => include_bytes!("glyphs/radio.png"),
      Glyph::Soundboard => include_bytes!("glyphs/soundboard.png"),
      Glyph::Stop => include_bytes!("glyphs/stop.png"),
      Glyph::Keyboard => include_bytes!("glyphs/keyboard.png"),
      Glyph::Folder => include_bytes!("glyphs/folder.png"),
      Glyph::Back => include_bytes!("glyphs/back.png"),
      Glyph::Forward => include_bytes!("glyphs/forward.png"),
      Glyph::Pin => include_bytes!("glyphs/pin.png"),
      Glyph::Full => include_bytes!("glyphs/full.png"),
      Glyph::Picture => include_bytes!("glyphs/picture.png"),
      Glyph::Gamepad => include_bytes!("glyphs/gamepad.png"),
      Glyph::Eye => include_bytes!("glyphs/eye.png"),
      Glyph::EyeOff => include_bytes!("glyphs/eye-off.png"),
   }
}

pub(crate) const fn id(glyph: Glyph) -> &'static str {
   match glyph {
      Glyph::Shuffle => "phencord-glyph-shuffle",
      Glyph::SmartShuffle => "phencord-glyph-smart-shuffle",
      Glyph::Previous => "phencord-glyph-previous",
      Glyph::Play => "phencord-glyph-play",
      Glyph::Pause => "phencord-glyph-pause",
      Glyph::Next => "phencord-glyph-next",
      Glyph::Repeat => "phencord-glyph-repeat",
      Glyph::RepeatOne => "phencord-glyph-repeat-one",
      Glyph::Volume => "phencord-glyph-volume",
      Glyph::Muted => "phencord-glyph-muted",
      Glyph::Devices => "phencord-glyph-devices",
      Glyph::Computer => "phencord-glyph-computer",
      Glyph::Phone => "phencord-glyph-phone",
      Glyph::Speaker => "phencord-glyph-speaker",
      Glyph::Expand => "phencord-glyph-expand",
      Glyph::Plus => "phencord-glyph-plus",
      Glyph::PlusCircle => "phencord-glyph-plus-circle",
      Glyph::CheckCircle => "phencord-glyph-check-circle",
      Glyph::Circle => "phencord-glyph-circle",
      Glyph::Search => "phencord-glyph-search",
      Glyph::Clock => "phencord-glyph-clock",
      Glyph::Heart => "phencord-glyph-heart",
      Glyph::HeartLine => "phencord-glyph-heart-line",
      Glyph::Dots => "phencord-glyph-dots",
      Glyph::Playing => "phencord-glyph-playing",
      Glyph::Lyrics => "phencord-glyph-lyrics",
      Glyph::Queue => "phencord-glyph-queue",
      Glyph::Info => "phencord-glyph-info",
      Glyph::Minus => "phencord-glyph-minus",
      Glyph::Person => "phencord-glyph-person",
      Glyph::Disc => "phencord-glyph-disc",
      Glyph::Home => "phencord-glyph-home",
      Glyph::Friends => "phencord-glyph-friends",
      Glyph::Headphones => "phencord-glyph-headphones",
      Glyph::Cross => "phencord-glyph-cross",
      Glyph::Link => "phencord-glyph-link",
      Glyph::Sort => "phencord-glyph-sort",
      Glyph::ArrowUp => "phencord-glyph-arrow-up",
      Glyph::ArrowDown => "phencord-glyph-arrow-down",
      Glyph::ToTop => "phencord-glyph-to-top",
      Glyph::ToEnd => "phencord-glyph-to-end",
      Glyph::Pencil => "phencord-glyph-pencil",
      Glyph::Trash => "phencord-glyph-trash",
      Glyph::Grip => "phencord-glyph-grip",
      Glyph::Radio => "phencord-glyph-radio",
      Glyph::Soundboard => "phencord-glyph-soundboard",
      Glyph::Stop => "phencord-glyph-stop",
      Glyph::Keyboard => "phencord-glyph-keyboard",
      Glyph::Folder => "phencord-glyph-folder",
      Glyph::Back => "phencord-glyph-back",
      Glyph::Forward => "phencord-glyph-forward",
      Glyph::Pin => "phencord-glyph-pin",
      Glyph::Full => "phencord-glyph-full",
      Glyph::Picture => "phencord-glyph-picture",
      Glyph::Gamepad => "phencord-glyph-gamepad",
      Glyph::Eye => "phencord-glyph-eye",
      Glyph::EyeOff => "phencord-glyph-eye-off",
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
         Glyph::SmartShuffle,
         Glyph::Previous,
         Glyph::Play,
         Glyph::Pause,
         Glyph::Next,
         Glyph::Repeat,
         Glyph::RepeatOne,
         Glyph::Volume,
         Glyph::Muted,
         Glyph::Devices,
         Glyph::Computer,
         Glyph::Phone,
         Glyph::Speaker,
         Glyph::Expand,
         Glyph::Plus,
         Glyph::PlusCircle,
         Glyph::CheckCircle,
         Glyph::Circle,
         Glyph::Search,
         Glyph::Clock,
         Glyph::Heart,
         Glyph::HeartLine,
         Glyph::Dots,
         Glyph::Playing,
         Glyph::Lyrics,
         Glyph::Queue,
         Glyph::Info,
         Glyph::Minus,
         Glyph::Person,
         Glyph::Disc,
         Glyph::Home,
         Glyph::Friends,
         Glyph::Headphones,
         Glyph::Cross,
         Glyph::Link,
         Glyph::Sort,
         Glyph::ArrowUp,
         Glyph::ArrowDown,
         Glyph::ToTop,
         Glyph::ToEnd,
         Glyph::Pencil,
         Glyph::Trash,
         Glyph::Grip,
         Glyph::Radio,
         Glyph::Soundboard,
         Glyph::Stop,
         Glyph::Folder,
         Glyph::Keyboard,
         Glyph::Back,
         Glyph::Forward,
         Glyph::Pin,
         Glyph::Full,
         Glyph::Picture,
         Glyph::Gamepad,
         Glyph::Eye,
         Glyph::EyeOff,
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
