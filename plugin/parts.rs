//! UI elements that Phencord's own `Ui` doesn't have. `host/draw.rs` draws them.

use phencord_themes::ElementStyle;

use super::effects::shapes::Shape;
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
      /// Several pictures can share it.
      id:     &'static str,
      path:   String,
      /// Scales with Discord's zoom, `radius` too.
      size:   f32,
      radius: f32,
   },
   /// The same, but only if the theme is dark. See `glow`.
   Glow { path: String, size: f32 },
   GlyphButton(GlyphButton),
   /// A piece of a curved line in this color and opacity.
   Shape {
      shape: Shape,
      color: (UiColor, f32),
   },
   /// Only the icon, for something that can be clicked as a whole.
   Icon {
      glyph: Glyph,
      size:  f32,
      color: UiColor,
   },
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
   /// A name in a row that leads somewhere. The keyboard skips it, the menu of the song has
   /// the same.
   pub(crate) is_link:  bool,
   /// The same for the right button.
   pub(crate) right_press: Option<UiAction>,
   pub(crate) drag:     Option<Drag>,
   /// Key of the action that is sent when the mouse comes (argument 1) and goes
   /// (argument 0).
   pub(crate) hover:    Option<u32>,
   pub(crate) area:     Option<Area>,
   /// Remembers where it is when it's clicked, so that something can open there.
   pub(crate) tells_place: bool,
   pub(crate) layer:    Option<Layer>,
   /// Lets Discord scroll it. The name has to be another one if the content is
   /// something new, or that would start at the old position.
   pub(crate) scroll:   Option<String>,
   pub(crate) children: Vec<Ui>,
}

/// Colors of Discord's own windows. Clicks don't reach what is behind a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layer {
   /// Darkens everything behind the window.
   Shade,
   Window,
   /// Can't be seen.
   Clear,
}

/// A list that `scroll` moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Area {
   /// One of the constants in `scroll`.
   pub(crate) index: usize,
   /// How wide it is without Discord's zoom, 0 if that depends on the window.
   pub(crate) width: f32,
}

/// Makes a box a slider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Drag {
   /// Key of the action that is sent on a click and while dragging. Its argument
   /// is the position of the knob, from 0 (left) to 100 (right). For a vertical
   /// one it's 0 (top) to 10000 (bottom).
   pub(crate) key:         u32,
   /// Length of the knob, relative to the height of the box.
   pub(crate) knob:        f32,
   pub(crate) is_vertical: bool,
   /// Key of the action for when it's let go, its argument is 1. It's 0 if we have
   /// missed that.
   pub(crate) end:         Option<u32>,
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
   /// With a star.
   SmartShuffle,
   Previous,
   Play,
   Pause,
   Next,
   Repeat,
   RepeatOne,
   Volume,
   Muted,
   /// A computer with a phone, opens the list of your devices.
   Devices,
   Computer,
   Phone,
   Speaker,
   /// Opens the big player.
   Expand,
   Plus,
   /// In a circle, adds a song to playlists.
   PlusCircle,
   /// The song is in a playlist.
   CheckCircle,
   Circle,
   Search,
   Clock,
   Heart,
   /// Only its outline.
   HeartLine,
   /// Three dots, opens the menu of a song.
   Dots,
   /// The right side with the current song.
   Playing,
   Lyrics,
   Queue,
   Info,
   Minus,
   Person,
   Disc,
   Link,
   Home,
   Friends,
   /// Listen along with a friend.
   Headphones,
   Cross,
   /// Lines of different lengths.
   Sort,
   ArrowUp,
   ArrowDown,
   /// An arrow to a line.
   ToTop,
   ToEnd,
   Pencil,
   Trash,
   /// Six dots, moves a song.
   Grip,
   Radio,
   /// Opens the soundboard, nine pads.
   Soundboard,
   Stop,
   Folder,
   Keyboard,
   /// Arrows to the left and the right.
   Back,
   Forward,
   Pin,
   /// Four corners, as large as Discord's window.
   Full,
   Picture,
   /// Opens Better CustomRPC.
   Gamepad,
   /// Others see what you listen to, or they don't.
   Eye,
   EyeOff,
}
