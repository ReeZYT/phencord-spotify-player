//! Colors, sizes and fonts of the player, all in one place.

use crate::plugins::api::UiColor;

pub(crate) const GREEN: UiColor = UiColor::Rgb(0x001E_D760);
pub(crate) const WHITE: UiColor = UiColor::Rgb(0x00FF_FFFF);
pub(crate) const DARK: UiColor = UiColor::Rgb(0);
pub(crate) const RED: UiColor = UiColor::Rgb(0x00F2_3F43);
pub(crate) const PURPLE: UiColor = UiColor::Rgb(0x0050_38A0);

/// How strong a gray ground is. Everything lies on Discord's own background, so
/// it fits every theme.
pub(crate) mod ground {
   pub(crate) const PANE: f32 = 0.06;
   pub(crate) const HOVER: f32 = 0.1;
   pub(crate) const FIELD: f32 = 0.14;
   pub(crate) const CHOSEN: f32 = 0.18;
   pub(crate) const EMPTY: f32 = 0.2;
   pub(crate) const CHOSEN_HOVER: f32 = 0.26;
   /// Bars, what is still to come.
   pub(crate) const BAR: f32 = 0.35;
}
/// The same for thin lines.
pub(crate) const HAIRLINE: f32 = 0.18;

/// Space around everything.
pub(crate) const SPACE: f32 = 16.0;
/// Space between the things in a row.
pub(crate) const GAP: f32 = 12.0;
/// Space between the boxes in the window.
pub(crate) const BETWEEN: f32 = 8.0;

pub(crate) mod radius {
   pub(crate) const COVER: f32 = 4.0;
   pub(crate) const ROW: f32 = 6.0;
   pub(crate) const PANE: f32 = 8.0;
   pub(crate) const WINDOW: f32 = 12.0;
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Font {
   pub(crate) size:   f32,
   /// Of the whole line.
   pub(crate) height: f32,
   pub(crate) weight: f32,
}

impl Font {
   pub(crate) const HUGE: Self = Self::new(32.0, 42.0, 800.0);
   pub(crate) const LARGE: Self = Self::new(20.0, 26.0, 700.0);
   /// The title in the small player.
   pub(crate) const SONG: Self = Self::new(16.0, 19.0, 600.0);
   pub(crate) const HEADING: Self = Self::new(16.0, 20.0, 700.0);
   pub(crate) const TITLE: Self = Self::new(15.0, 20.0, 500.0);
   pub(crate) const TEXT: Self = Self::new(14.0, 18.0, 400.0);
   /// What somebody types.
   pub(crate) const FIELD: Self = Self::new(14.0, 20.0, 400.0);
   pub(crate) const BUTTON: Self = Self::new(14.0, 18.0, 500.0);
   pub(crate) const SMALL: Self = Self::new(13.0, 17.0, 400.0);
   pub(crate) const TINY: Self = Self::new(12.0, 16.0, 400.0);

   const fn new(size: f32, height: f32, weight: f32) -> Self {
      Self {
         size,
         height,
         weight,
      }
   }
}
