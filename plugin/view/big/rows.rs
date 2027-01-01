//! The songs in the middle, each one is a row with its number, title, album, when it was
//! added, and its length.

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
         language::{
            date,
            say,
            say_with,
         },
         library::{
            SortBy,
            Track,
         },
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
      ALBUM_OF,
      ARTISTS,
      ARTIST_OF,
      DROP,
      GRAB,
      MENU,
      PLAY_SIGN,
      PLAY_TRACK,
      SORT_COLUMN,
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
      artists,
      centered,
      column,
      cover,
      ground_of,
      icon,
      link,
      muted,
      plain_row,
      small_button,
      words,
   },
   podcast::{
      is_podcast,
      second_line,
      texts,
   },
   scroller::Row,
   tools,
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

/// What the columns below are. A click on one sorts the playlist by it.
pub(super) fn columns(scene: &Scene<'_>) -> Ui {
   let shelf = scene.shelf;
   let [title, album, added] = texts(scene);
   let marked = shelf.marked.count();
   let first = if marked > 1 { say_with("{} songs marked", marked) } else { say("Title").to_owned() };
   let mut parts = vec![
      fixed(NUMBER, JustifyVal::Center, heading(scene, SortBy::Playlist, muted("#", NUMBER))),
      column(vec![heading(scene, SortBy::Title, muted(&first, title - 20.0))]),
   ];
   if album > 0.0 {
      parts.push(fixed(album, JustifyVal::Start, heading(scene, SortBy::Album, muted(say("Album"), album - 20.0))));
   }
   if added > 0.0 {
      parts.push(fixed(added, JustifyVal::Start, heading(scene, SortBy::Added, muted(say("Added"), added - 20.0))));
   }
   let buttons = if shelf.can_add() { 2.0 * SMALL_BUTTON + GAP } else { SMALL_BUTTON };
   let clock = icon(Glyph::Clock, 14.0, UiColor::Muted);
   parts.push(fixed(LENGTH, JustifyVal::End, heading(scene, SortBy::Length, clock)));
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

/// The chosen one has an arrow.
fn heading(scene: &Scene<'_>, by: SortBy, name: Ui) -> Ui {
   let order = &scene.shelf.order;
   let arrow = tools::arrow(by, order.is_reversed).filter(|_| order.by == by && scene.shelf.can_sort());
   let mut parts = vec![name];
   parts.extend(arrow.map(|glyph| icon(glyph, 12.0, GREEN)));
   let index = SortBy::ALL.iter().position(|other| *other == by).unwrap_or(0);
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(4.0),
      height: px(24.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let press = scene.shelf.can_sort().then(|| UiAction::new(SORT_COLUMN, index as u64));
   let button = Panel {
      press,
      ..panel(look, parts)
   };
   boxed(panel(ElementStyle::default(), vec![boxed(button)]))
}

/// The songs that are on the screen, the playing one is green.
pub(super) fn track_rows<'a>(scene: &'a Scene<'a>) -> Vec<Row<'a>> {
   let current = scene.now.map(NowPlaying::song);
   let playing = current.and_then(|current| scene.shelf.position_of(current));
   let order = scene.shelf.order();
   let last = order.len().saturating_sub(1);
   let rows = order.into_iter().enumerate().take(scene.shelf.songs_shown());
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
   let is_marked = shelf.marked.has(index);
   let [title, album, added] = texts(scene);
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
   let sign = Panel {
      press: Some(UiAction::new(PLAY_SIGN, index)),
      is_link: true,
      ..centered(NUMBER, sign)
   };
   // Spotify has no page for files on a PC.
   let has_links = track.uri.starts_with("spotify:track:");
   let link_color = if is_hovered { UiColor::Strong } else { UiColor::Muted };
   let about = if has_links && !track.artist.is_empty() && !is_podcast(scene) {
      artists(&track.artist, Font::SMALL, title, link_color, |artist| {
         UiAction::new(ARTIST_OF, index * ARTISTS + artist)
      })
   } else {
      muted(&second_line(scene, track), title)
   };
   let mut parts = vec![
      boxed(sign),
      cover(shelf.cover(track.cover_url.as_ref()), COVER),
      column(vec![
         words(&track.title, Font::TITLE, title, color),
         about,
      ]),
   ];
   if album > 0.0 {
      let name = if has_links {
         link(&track.album, Font::SMALL, album, link_color, UiAction::new(ALBUM_OF, index))
      } else {
         muted(&track.album, album)
      };
      parts.push(fixed(album, JustifyVal::Start, name));
   }
   if added > 0.0 {
      parts.push(fixed(added, JustifyVal::Start, muted(&added_at(track, scene.time), added)));
   }
   parts.push(fixed(LENGTH, JustifyVal::End, muted(&text::time(track.duration_ms), LENGTH + 10.0)));
   if shelf.can_add() {
      parts.push(add_button(shelf.is_saved(&track.uri), UiAction::new(ADD, index)));
   }
   let menu = UiAction::new(MENU, index);
   parts.push(small_button(Glyph::Dots, UiColor::Muted, menu));
   if is_hovered && (shelf.can_arrange() || shelf.can_add()) {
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
      ..plain_row(ground_of(is_marked, is_hovered), parts)
   };
   row.look.position = Some(PositionVal::Relative);
   row.look.opacity = dragging::songs().contains(&index).then_some(0.4);
   boxed(row)
}

/// Like in Spotify it's only a date if it was some time ago.
fn added_at(track: &Track, now: u64) -> String {
   match text::days_since(&track.added, now) {
      Some(0) => say("Today").to_owned(),
      Some(1) => say("Yesterday").to_owned(),
      Some(days @ 2..=30) => say_with("{} days ago", days),
      _ => date(track.added.get(..10).unwrap_or_default()),
   }
}

/// Drags the song to another place or playlist, see `dragging`.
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
