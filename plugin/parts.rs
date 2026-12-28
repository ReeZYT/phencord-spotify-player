//! What the player is made of besides Phencord's own `Ui`. `host/draw.rs` turns
//! it into elements of Discord.

use phencord_themes::ElementStyle;

use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Part {
   Panel(Panel),
   /// A square picture from a file.
   File {
      /// Tells the pictures of one element apart.
      id:     &'static str,
      path:   String,
      /// Follows Discord's zoom, as does `radius`.
      size:   f32,
      radius: f32,
   },
   GlyphButton(GlyphButton),
}

impl From<Part> for Ui {
   fn from(part: Part) -> Self {
      Self::SpotifyPart(Box::new(part))
   }
}

/// A box with a look of its own. Its children stand side by side, or below each
/// other with a `flex_direction` of `Column`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Panel {
   pub(crate) look:     ElementStyle,
   /// Color and opacity of the ground.
   pub(crate) ground:   Option<(UiColor, f32)>,
   /// Color and opacity of the border.
   pub(crate) line:     Option<(UiColor, f32)>,
   /// A press with the left mouse button on it reports this.
   pub(crate) press:    Option<UiAction>,
   pub(crate) children: Vec<Ui>,
}

/// A button with a drawing Discord has no icon for. Where Discord cannot show
/// it, its own `icon` takes the place, and `fallback` without one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GlyphButton {
   pub(crate) glyph:    Glyph,
   pub(crate) icon:     &'static str,
   pub(crate) fallback: &'static str,
   pub(crate) tooltip:  String,
   pub(crate) size:     f32,
   pub(crate) color:    UiColor,
   pub(crate) action:   UiAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Glyph {
   Shuffle,
   Previous,
   Play,
   Pause,
   Next,
   Repeat,
   RepeatOne,
}
