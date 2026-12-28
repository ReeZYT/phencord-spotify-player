//! UI elements that Phencord's own `Ui` doesn't have. `host/draw.rs` draws them.

use phencord_themes::ElementStyle;

use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // always in a Box, see below
pub(crate) enum Part {
   Panel(Panel),
   /// Square image from a file.
   File {
      /// Has to be unique within the player.
      id:     &'static str,
      path:   String,
      /// Scales with Discord's zoom, `radius` too.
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

/// A flexbox. Children are next to each other unless `look.flex_direction` is
/// `Column`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Panel {
   pub(crate) look:     ElementStyle,
   /// Background color and opacity.
   pub(crate) ground:   Option<(UiColor, f32)>,
   /// Border color and opacity.
   pub(crate) line:     Option<(UiColor, f32)>,
   /// Sent to `on_ui_action` on a left click.
   pub(crate) press:    Option<UiAction>,
   pub(crate) children: Vec<Ui>,
}

/// Button with one of our own icons. If that can't be drawn it uses Discord's
/// `icon`, and `fallback` if there is no such icon.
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
