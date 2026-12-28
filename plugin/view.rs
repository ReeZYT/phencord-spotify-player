//! How the player looks.

use phencord_themes::{
   AlignVal,
   CornerRadii,
   EdgeLengths,
   ElementStyle,
   FlexDir,
   JustifyVal,
   LengthVal,
   OverflowVal,
   PositionVal,
};

use super::{
   parts::{
      Glyph,
      GlyphButton,
      Panel,
      Part,
   },
   state::{
      Now,
      Repeat,
   },
   text,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

pub(super) const SHUFFLE: u32 = 1;
pub(super) const PREVIOUS: u32 = 2;
pub(super) const TOGGLE: u32 = 3;
pub(super) const NEXT: u32 = 4;
pub(super) const REPEAT: u32 = 5;
pub(super) const FOLD: u32 = 6;
pub(super) const OPEN: u32 = 7;
/// The argument is the part of the bar that was pressed.
pub(super) const SEEK: u32 = 8;

/// Discord tells which element was pressed, not where. So the bar has many.
pub(super) const PARTS: u64 = 72;

const GREEN: UiColor = UiColor::Rgb(0x001E_D760);
const BUTTON: f32 = 32.0;
/// A line below the player.
const LINE: f32 = 1.0;
const COVER: f32 = 48.0;
const SMALL_COVER: f32 = 32.0;
/// The bar with the room above it, and the times below it.
const BAR_ABOVE: f32 = 2.0;
const BAR: f32 = 16.0;
const TIMES: f32 = 16.0;
const BUTTONS_ABOVE: f32 = 4.0;
const PADDING: f32 = 12.0;
/// Room for a title beside the cover while Discord's lists have the width they
/// come with. In narrower ones the end of the line is cut off.
const TITLE_ROOM: f32 = 232.0;
const SMALL_TITLE_ROOM: f32 = 208.0;

/// What the user wants to see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Looks {
   pub(super) album:  bool,
   pub(super) folded: bool,
}

/// A length that follows Discord's zoom.
const fn px(length: f32) -> Option<LengthVal> {
   Some(LengthVal::Rem(length / 16.0))
}

const FULL: Option<LengthVal> = Some(LengthVal::Fraction(1.0));
const ZERO: Option<LengthVal> = Some(LengthVal::DevicePx(0.0));

const fn edges(top: f32, right: f32, bottom: f32, left: f32) -> EdgeLengths {
   EdgeLengths {
      top:    px(top),
      right:  px(right),
      bottom: px(bottom),
      left:   px(left),
   }
}

const fn round(radius: f32) -> CornerRadii {
   CornerRadii {
      top_left:     px(radius),
      top_right:    px(radius),
      bottom_right: px(radius),
      bottom_left:  px(radius),
   }
}

fn panel(look: ElementStyle, children: Vec<Ui>) -> Panel {
   Panel {
      look,
      children,
      ..Panel::default()
   }
}

fn boxed(panel: Panel) -> Ui {
   Part::Panel(panel).into()
}

/// One line, whatever it says. Discord would go on in the next one, which is
/// out of sight.
fn line(text: String, size: f32, height: f32, weight: f32, color: UiColor) -> Ui {
   let look = ElementStyle {
      font_size: px(size),
      font_weight: Some(weight),
      line_height: px(height),
      height: px(height),
      min_width: ZERO,
      flex_shrink: Some(0.0),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![Ui::text(text).color(color)]))
}

fn button(
   key: u32,
   glyph: Glyph,
   icon: &'static str,
   fallback: &'static str,
   tip: &str,
) -> GlyphButton {
   GlyphButton {
      glyph,
      icon,
      fallback,
      tooltip: tip.to_owned(),
      size: BUTTON,
      color: UiColor::Muted,
      action: UiAction::new(key, 0),
   }
}

/// Green while it is on.
fn switch(button: GlyphButton, on: bool) -> Ui {
   let color = if on { GREEN } else { button.color };
   Part::GlyphButton(GlyphButton { color, ..button }).into()
}

fn toggle(now: &Now) -> Ui {
   let button = if now.song().is_playing {
      button(TOGGLE, Glyph::Pause, "Pause", "❚❚", "Pause")
   } else {
      button(TOGGLE, Glyph::Play, "Play", "▶", "Play")
   };
   switch(button, false)
}

fn cover(now: &Now, side: f32) -> Ui {
   let picture = now.song().cover.as_ref().map(|path| {
      Part::File {
         id:     "phencord-player-cover",
         path:   path.clone(),
         size:   side,
         radius: 4.0,
      }
      .into()
   });
   let look = ElementStyle {
      width: px(side),
      height: px(side),
      flex_shrink: Some(0.0),
      corner_radii: round(4.0),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((UiColor::Muted, 0.2)),
      press: Some(UiAction::new(OPEN, 0)),
      ..panel(look, picture.into_iter().collect())
   })
}

/// Cover, what plays, and the arrow that folds the player.
fn head(now: &Now, looks: Looks) -> Ui {
   let song = now.song();
   let (side, room) = if looks.folded {
      (SMALL_COVER, SMALL_TITLE_ROOM)
   } else {
      (COVER, TITLE_ROOM)
   };
   let title = text::fit(&song.title, 16.0, room);
   let mut words = vec![line(title, 16.0, 19.0, 600.0, UiColor::Strong)];
   let mut quiet = |said: &str| {
      if !said.is_empty() {
         let said = text::fit(said, 12.0, room);
         words.push(line(said, 12.0, 14.5, 400.0, UiColor::Muted));
      }
   };
   quiet(&song.artist);
   if looks.album && !looks.folded {
      quiet(&song.album);
   }
   let column = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      justify_content: Some(JustifyVal::Center),
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      min_width: ZERO,
      ..ElementStyle::default()
   };
   let mut parts = vec![cover(now, side), boxed(panel(column, words))];
   if looks.folded {
      parts.push(toggle(now));
   }
   let (arrow, tip) = if looks.folded {
      ("ChevronSmallUp", "Show the whole player")
   } else {
      ("ChevronSmallDown", "Fold the player")
   };
   parts.push(Ui::IconButton {
      icon:     arrow,
      fallback: if looks.folded { "▴" } else { "▾" },
      tooltip:  tip.to_owned(),
      size:     24.0,
      color:    None,
      action:   UiAction::new(FOLD, 0),
   });
   let row = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(8.0),
      height: px(side),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(row, parts))
}

/// The bar shows the place in the song and takes presses, also a little above
/// and below it.
fn bar(now: &Now, at: u64) -> Ui {
   let song = now.song();
   let share = match song.duration_ms {
      0 => 0.0,
      end => (now.position(at) as f64 / end as f64) as f32,
   };
   let done = ElementStyle {
      width: Some(LengthVal::Fraction(share)),
      height: FULL,
      corner_radii: round(2.0),
      ..ElementStyle::default()
   };
   let track = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top: px(6.0),
         left: ZERO,
         right: ZERO,
         bottom: None,
      },
      height: px(4.0),
      corner_radii: round(2.0),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   let track = Panel {
      ground: Some((UiColor::Muted, 0.35)),
      ..panel(track, vec![boxed(Panel {
         ground: Some((UiColor::Strong, 1.0)),
         ..panel(done, Vec::new())
      })])
   };
   let mut parts = vec![boxed(track)];
   if song.can_seek && song.duration_ms > 0 {
      let part = |i| {
         let look = ElementStyle {
            flex_grow: Some(1.0),
            height: FULL,
            ..ElementStyle::default()
         };
         boxed(Panel {
            press: Some(UiAction::new(SEEK, i)),
            ..panel(look, Vec::new())
         })
      };
      let over = ElementStyle {
         position: Some(PositionVal::Absolute),
         inset: EdgeLengths {
            top:    ZERO,
            right:  ZERO,
            bottom: ZERO,
            left:   ZERO,
         },
         ..ElementStyle::default()
      };
      parts.push(boxed(panel(over, (0..PARTS).map(part).collect())));
   }
   let around = ElementStyle {
      position: Some(PositionVal::Relative),
      width: FULL,
      height: px(BAR),
      margin: edges(BAR_ABOVE, 0.0, 0.0, 0.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(around, parts))
}

/// The place in the song that belongs to a pressed part of the bar.
pub(super) const fn place_of(part: u64, duration_ms: u64) -> u64 {
   if part == 0 {
      return 0;
   }
   duration_ms * (2 * part + 1) / (2 * PARTS)
}

fn times(now: &Now, at: u64) -> Ui {
   let time = |ms| line(text::time(ms), 12.0, TIMES, 400.0, UiColor::Muted);
   let row = ElementStyle {
      justify_content: Some(JustifyVal::SpaceBetween),
      width: FULL,
      ..ElementStyle::default()
   };
   let end = now.song().duration_ms;
   boxed(panel(row, vec![time(now.position(at)), time(end)]))
}

fn buttons(now: &Now) -> Ui {
   let song = now.song();
   let mut row = Vec::with_capacity(5);
   if let Some(on) = song.shuffle {
      let tip = if on { "Shuffle is on" } else { "Shuffle is off" };
      let shuffle = button(SHUFFLE, Glyph::Shuffle, "ArrowsLeftRight", "⇄", tip);
      row.push(switch(shuffle, on));
   }
   let previous = button(PREVIOUS, Glyph::Previous, "SkipBackward", "⏮", "Previous");
   row.push(switch(previous, false));
   row.push(toggle(now));
   let next = button(NEXT, Glyph::Next, "SkipForward", "⏭", "Next");
   row.push(switch(next, false));
   if let Some(repeat) = song.repeat {
      let (glyph, tip) = match repeat {
         Repeat::Off => (Glyph::Repeat, "Repeat is off"),
         Repeat::All => (Glyph::Repeat, "Repeats everything"),
         Repeat::One => (Glyph::RepeatOne, "Repeats this song"),
      };
      let button = button(REPEAT, glyph, "Refresh", "↻", tip);
      row.push(switch(button, repeat != Repeat::Off));
   }
   let look = ElementStyle {
      justify_content: Some(JustifyVal::Center),
      align_items: Some(AlignVal::Center),
      column_gap: px(4.0),
      margin: edges(BUTTONS_ABOVE, 0.0, 0.0, 0.0),
      height: Some(LengthVal::DevicePx(BUTTON)),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, row))
}

/// Holds the room for the player. Discord paints the ground of its panels over
/// what stands first in them, so the player itself comes last ([`pinned`]).
///
/// A part of its height follows Discord's zoom and a part does not, as the
/// buttons of Discord do not either.
pub(super) fn room(now: &Now, looks: Looks) -> Ui {
   let has_bar = now.song().duration_ms > 0;
   let (zoomed, fixed) = if looks.folded {
      (SMALL_COVER, 0.0)
   } else {
      let bar = if has_bar { BAR_ABOVE + BAR + TIMES } else { 0.0 };
      (COVER + bar + BUTTONS_ABOVE, BUTTON)
   };
   let part = |height| {
      boxed(panel(
         ElementStyle {
            height,
            flex_shrink: Some(0.0),
            ..ElementStyle::default()
         },
         Vec::new(),
      ))
   };
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      part(px(zoomed + 2.0 * PADDING)),
      part(Some(LengthVal::DevicePx(fixed + LINE))),
   ]))
}

/// The player over the [`room`] at the top of the panels.
pub(super) fn pinned(now: &Now, at: u64, looks: Looks) -> Ui {
   let look = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top:    ZERO,
         right:  ZERO,
         left:   ZERO,
         bottom: None,
      },
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![player(now, at, looks)]))
}

/// The player as it is at the time `at`.
pub(super) fn player(now: &Now, at: u64, looks: Looks) -> Ui {
   let mut parts = vec![head(now, looks)];
   if !looks.folded {
      if now.song().duration_ms > 0 {
         parts.push(bar(now, at));
         parts.push(times(now, at));
      }
      parts.push(buttons(now));
   }
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      flex_shrink: Some(0.0),
      width: FULL,
      padding: edges(PADDING, PADDING, PADDING, PADDING),
      border_widths: EdgeLengths {
         bottom: Some(LengthVal::DevicePx(LINE)),
         ..EdgeLengths::default()
      },
      ..ElementStyle::default()
   };
   boxed(Panel {
      line: Some((UiColor::Muted, 0.18)),
      ..panel(look, parts)
   })
}
