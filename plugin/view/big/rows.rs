//! The songs in the middle, each one is a row with its number, title, album and length.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   JustifyVal,
   LengthVal,
   PositionVal,
};

use super::{
   super::{
      super::{
         dragging,
         language::say,
         library::Track,
         parts::{
            Drag,
            Glyph,
            Panel,
         },
         state::{
            NowPlaying,
            Song,
         },
         text,
      },
      ADD,
      DROP,
      GRAB,
      MENU,
      PLAY_TRACK,
      style::{
         FULL,
         ZERO,
         boxed,
         edges,
         line,
         panel,
         px,
      },
      tokens::{
         Font,
         GAP,
         GREEN,
         HAIRLINE,
      },
   },
   Scene,
   pieces::{
      SMALL_BUTTON,
      add_button,
      centered,
      column,
      cover,
      ground_of,
      icon,
      muted,
      plain_row,
      small_button,
      words,
   },
   podcast::{
      second_line,
      texts,
   },
   scroller::Row,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

pub(super) const COVER: f32 = 40.0;
pub(super) const ROW: f32 = COVER + 14.0;
/// For the number or the play sign.
const NUMBER: f32 = 28.0;
const LENGTH: f32 = 40.0;
const HANDLE: f32 = 16.0;

fn fixed(width: f32, side: JustifyVal, child: Ui) -> Ui {
   let look = ElementStyle {
      justify_content: Some(side),
      width: px(width),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![child]))
}

/// What the columns below are.
pub(super) fn columns(scene: &Scene<'_>) -> Ui {
   let [title, album] = texts(scene);
   let mut parts = vec![
      fixed(NUMBER, JustifyVal::Center, muted("#", NUMBER)),
      column(vec![muted(say("Title"), title)]),
   ];
   if album > 0.0 {
      parts.push(fixed(album, JustifyVal::Start, muted("Album", album)));
   }
   let buttons = if scene.shelf.can_add() { 2.0 * SMALL_BUTTON + GAP } else { SMALL_BUTTON };
   parts.push(fixed(LENGTH, JustifyVal::End, icon(Glyph::Clock, 14.0, UiColor::Muted)));
   parts.push(fixed(buttons, JustifyVal::Start, muted("", 0.0)));
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(GAP),
      height: px(28.0),
      // The same space as the rows have.
      margin: edges(0.0, 8.0, 6.0, 8.0),
      padding: edges(0.0, 8.0, 0.0, 8.0),
      border_widths: EdgeLengths {
         bottom: Some(LengthVal::DevicePx(1.0)),
         ..EdgeLengths::default()
      },
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      line: Some((UiColor::Muted, HAIRLINE)),
      ..panel(look, parts)
   })
}

/// The songs that are on the screen, the playing one is green.
pub(super) fn track_rows<'a>(scene: &'a Scene<'a>) -> Vec<Row<'a>> {
   let current = scene.now.map(NowPlaying::song);
   let playing = current.and_then(|current| scene.shelf.position_of(current));
   let order = scene.shelf.order();
   let last = order.len().saturating_sub(1);
   let rows = order.into_iter().enumerate();
   rows
      .map(|(position, index)| {
         let track = &scene.shelf.tracks()[index];
         let current = current.filter(|_| playing == Some(index));
         Row::new(ROW, move |is_hovered| {
            let place = Place {
               position,
               index: index as u64,
               is_last: position == last,
               is_hovered,
            };
            song(scene, track, place, current)
         })
      })
      .collect()
}

#[derive(Clone, Copy)]
struct Place {
   /// The number that is shown.
   position:   usize,
   /// The one that the clicks need, see `Shelf::order`.
   index:      u64,
   is_last:    bool,
   is_hovered: bool,
}

/// `current` is there if this is the song that plays or is paused.
fn song(scene: &Scene<'_>, track: &Track, place: Place, current: Option<&Song>) -> Ui {
   let shelf = scene.shelf;
   let index = place.index;
   let held = dragging::held();
   let is_hovered = place.is_hovered && held.is_none();
   let [title, album] = texts(scene);
   let (color, sign_color) = match current {
      Some(_) => (GREEN, GREEN),
      None => (UiColor::Strong, UiColor::Muted),
   };
   let sign = if current.is_some_and(|song| song.is_playing) {
      icon(Glyph::Pause, 16.0, GREEN)
   } else if is_hovered || shelf.is_searching() {
      icon(Glyph::Play, 16.0, sign_color)
   } else {
      line((place.position + 1).to_string(), 14.0, 18.0, 400.0, sign_color)
   };
   let mut parts = vec![
      boxed(centered(NUMBER, sign)),
      cover(shelf.cover(track.cover_url.as_ref()), COVER),
      column(vec![
         words(&track.title, Font::TITLE, title, color),
         muted(&second_line(scene, track), title),
      ]),
   ];
   if album > 0.0 {
      parts.push(fixed(album, JustifyVal::Start, muted(&track.album, album)));
   }
   parts.push(fixed(LENGTH, JustifyVal::End, muted(&text::time(track.duration_ms), LENGTH + 10.0)));
   if shelf.can_add() {
      parts.push(add_button(shelf.is_saved(&track.uri), UiAction::new(ADD, index)));
   }
   let menu = UiAction::new(MENU, index);
   parts.push(small_button(Glyph::Dots, UiColor::Muted, menu));
   if is_hovered && shelf.can_arrange() {
      parts.push(handle());
   }
   if let Some((_, Some(gap))) = held {
      let is_above = gap == place.position;
      if is_above || (place.is_last && gap > place.position) {
         parts.push(gap_line(is_above));
      }
   }
   let mut row = Panel {
      press: Some(UiAction::new(PLAY_TRACK, index)),
      right_press: Some(menu),
      tells_place: true,
      ..plain_row(ground_of(false, is_hovered), parts)
   };
   row.look.position = Some(PositionVal::Relative);
   row.look.opacity = held.filter(|(held, _)| *held == index).map(|_| 0.4);
   boxed(row)
}

/// Drags the song to another place, see `dragging`.
fn handle() -> Ui {
   let mut handle = centered(HANDLE, icon(Glyph::Grip, 14.0, UiColor::Muted));
   handle.look.position = Some(PositionVal::Absolute);
   handle.look.inset = EdgeLengths {
      top: ZERO,
      left: ZERO,
      ..EdgeLengths::default()
   };
   handle.look.height = FULL;
   handle.drag = Some(grabbed());
   boxed(handle)
}

/// Listens to the mouse while a song is held.
pub(super) const fn grabbed() -> Drag {
   Drag {
      key:         GRAB,
      knob:        0.0,
      is_vertical: true,
      end:         Some(DROP),
   }
}

/// Where the song would go.
fn gap_line(is_above: bool) -> Ui {
   let [top, bottom] = if is_above { [px(-1.0), None] } else { [None, px(-1.0)] };
   let look = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top,
         bottom,
         left: ZERO,
         right: ZERO,
      },
      height: px(2.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((GREEN, 1.0)),
      ..panel(look, Vec::new())
   })
}
