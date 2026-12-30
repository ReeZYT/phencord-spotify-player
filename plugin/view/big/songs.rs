//! The middle: the songs of the opened list, or what the search found. The other
//! pages have files of their own.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   JustifyVal,
   LengthVal,
};

use super::{
   super::{
      super::{
         language::say,
         library::{
            Filter,
            Kind,
            List,
            Load,
            Page,
            Track,
            Tracks,
         },
         parts::{
            Glyph,
            Panel,
         },
         scroll,
         state::{
            NowPlaying,
            Song,
         },
         text,
      },
      ADD,
      FOUND_FILTER,
      MENU,
      MORE,
      OPEN_FOUND,
      PLAY_FOUND,
      PLAY_TRACK,
      style::{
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
   chips::chips,
   head::head,
   home,
   lists::{
      self,
      entry,
   },
   pane,
   pieces::{
      SMALL_BUTTON,
      add_button,
      centered,
      column,
      cover,
      ground_of,
      heading,
      icon,
      list_cover,
      muted,
      row,
      small_button,
      song_row,
      words,
   },
   podcast::{
      second_line,
      texts,
   },
   profile,
   scroller::{
      Row,
      scroller,
   },
   states::{
      empty,
      failed,
      loading,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const COVER: f32 = 40.0;
const ROW: f32 = COVER + 14.0;
const HEADING: f32 = 48.0;
/// For the number or the play sign.
const NUMBER: f32 = 28.0;
const LENGTH: f32 = 40.0;
/// So many songs are above everything else that the search found.
const FIRST_SONGS: usize = 6;

pub(super) fn songs(scene: &Scene<'_>) -> Ui {
   let parts = match (scene.shelf.page(), &scene.shelf.opened) {
      (Page::Found, _) => {
         vec![
            chips(&Filter::FOUND, scene.shelf.found_shown, FOUND_FILTER),
            found(scene),
         ]
      },
      (Page::Opened, Some((list, tracks))) => opened(scene, list, tracks),
      (Page::Profile, _) => vec![profile::profile(scene)],
      _ => vec![home::home(scene)],
   };
   let look = ElementStyle {
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   pane(look, parts)
}

fn found(scene: &Scene<'_>) -> Ui {
   let shelf = scene.shelf;
   let width = scene.room.songs;
   let found = match &shelf.found {
      Load::Loading => return loading(8, COVER, width),
      Load::Failed(why) => return failed(why, width),
      Load::Ready(found) => found,
   };
   let filter = shelf.found_shown;
   let mut rows = Vec::new();
   if matches!(filter, Filter::All | Filter::Songs) && !found.tracks.is_empty() {
      let count = if filter == Filter::All { FIRST_SONGS } else { usize::MAX };
      rows.push(Row::new(HEADING, move |_| heading("Songs", width)));
      rows.extend(track_rows(scene).into_iter().take(count));
   }
   for part in [Filter::Artists, Filter::Albums, Filter::Playlists, Filter::Podcasts] {
      if filter == Filter::All || filter == part {
         rows.extend(result_rows(scene, part));
      }
   }
   if rows.is_empty() {
      return empty(Glyph::Search, "Nothing found", "Try other words or another filter", width);
   }
   let name = format!("phencord-player-found-{filter:?}");
   scroller(scene, scroll::SONGS, 0.0, &name, &rows)
}

/// Artists, albums or playlists with a heading, see `Shelf::results`.
fn result_rows<'a>(scene: &'a Scene<'a>, part: Filter) -> Vec<Row<'a>> {
   let width = scene.room.songs;
   let results = scene.shelf.results().iter().zip(0..);
   let results = results.filter(|(list, _)| part.has(list.kind));
   let rows: Vec<_> = results
      .map(|(list, index)| {
         Row::new(lists::ROW, move |is_hovered| {
            let action = UiAction::new(OPEN_FOUND, index);
            let play = UiAction::new(PLAY_FOUND, index);
            let cover = list_cover(scene.shelf, list, lists::COVER);
            entry(scene, list, cover, action, ground_of(false, is_hovered), Some(play), width - 150.0)
         })
      })
      .collect();
   let title = match part {
      Filter::Artists => "Artists",
      Filter::Albums => "Albums",
      Filter::Podcasts => "Podcasts",
      _ => "Playlists",
   };
   let title = (!rows.is_empty()).then(|| Row::new(HEADING, move |_| heading(title, width)));
   title.into_iter().chain(rows).collect()
}

fn opened(scene: &Scene<'_>, list: &List, tracks: &Load<Tracks>) -> Vec<Ui> {
   let width = scene.room.songs;
   let (can_play, content) = match tracks {
      Load::Loading => (false, vec![loading(8, COVER, width)]),
      Load::Failed(why) => (false, vec![failed(why, width)]),
      Load::Ready(tracks) if tracks.items.is_empty() && tracks.albums.is_empty() => {
         let about = "Search for a song and add it with the plus";
         (false, vec![empty(Glyph::Plus, "There are no songs in it", about, width)])
      },
      Load::Ready(tracks) => {
         let mut rows = track_rows(scene);
         if tracks.next.is_some() {
            // They are loaded by themselves if somebody scrolls down to this.
            rows.push(Row::new(ROW, |is_hovered| {
               let more = words(say("Show more"), Font::BUTTON, 200.0, UiColor::Strong);
               row(UiAction::new(MORE, 0), ground_of(false, is_hovered), vec![more])
            }));
         }
         rows.extend(result_rows(scene, Filter::Albums));
         let name = format!("phencord-player-songs-{:?}-{}", list.kind, list.id);
         (true, vec![columns(scene), scroller(scene, scroll::SONGS, 0.0, &name, &rows)])
      },
   };
   let mut parts = vec![head(scene, list, can_play || list.kind == Kind::Artist)];
   parts.extend(content);
   parts
}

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
fn columns(scene: &Scene<'_>) -> Ui {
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
fn track_rows<'a>(scene: &'a Scene<'a>) -> Vec<Row<'a>> {
   let current = scene.now.map(NowPlaying::song);
   let position = current.and_then(|current| scene.shelf.position_of(current));
   let rows = scene.shelf.tracks().iter().enumerate();
   rows
      .map(|(index, track)| {
         let current = current.filter(|_| position == Some(index));
         Row::new(ROW, move |is_hovered| song(scene, track, index as u64, current, is_hovered))
      })
      .collect()
}

/// `current` is there if this is the song that plays or is paused.
fn song(scene: &Scene<'_>, track: &Track, index: u64, current: Option<&Song>, is_hovered: bool) -> Ui {
   let shelf = scene.shelf;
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
      line((index + 1).to_string(), 14.0, 18.0, 400.0, sign_color)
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
   song_row(UiAction::new(PLAY_TRACK, index), menu, ground_of(false, is_hovered), parts)
}
