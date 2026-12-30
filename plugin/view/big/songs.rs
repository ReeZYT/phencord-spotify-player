//! The middle: the songs of the opened list, or what the search found. The other
//! pages have files of their own.

use phencord_themes::ElementStyle;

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
            Tracks,
         },
         parts::Glyph,
         scroll,
      },
      FOUND_FILTER,
      MORE,
      OPEN_FOUND,
      PLAY_FOUND,
      style::{
         ZERO,
         boxed,
      },
      tokens::Font,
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
      ground_of,
      heading,
      list_cover,
      row,
      words,
   },
   profile,
   rows::{
      COVER,
      ROW,
      columns,
      track_rows,
   },
   scroller::{
      Row,
      scroller,
   },
   states::{
      empty,
      failed,
      loading,
   },
   tools::tools,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const HEADING: f32 = 48.0;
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
            boxed(entry(scene, list, cover, action, ground_of(false, is_hovered), Some(play), width - 150.0))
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
            // They are loaded by themselves if somebody scrolls down to this. To sort or
            // find songs all of them are needed.
            let is_loading = scene.shelf.is_ordered() || list.kind == Kind::Radio;
            let text = if is_loading { "Loading the other songs" } else { "Show more" };
            rows.push(Row::new(ROW, move |is_hovered| {
               let more = words(say(text), Font::BUTTON, 300.0, UiColor::Strong);
               row(UiAction::new(MORE, 0), ground_of(false, is_hovered), vec![more])
            }));
         }
         rows.extend(result_rows(scene, Filter::Albums));
         let order = &scene.shelf.order;
         let order = (order.by, order.is_reversed, &order.words);
         let name = format!("phencord-player-songs-{:?}-{}-{order:?}", list.kind, list.id);
         let mut parts: Vec<_> = tools(scene).into_iter().collect();
         if rows.is_empty() {
            parts.push(empty(Glyph::Search, "Nothing found", "No song in this playlist has these words", width));
         } else {
            parts.extend([columns(scene), scroller(scene, scroll::SONGS, 0.0, &name, &rows)]);
         }
         // A radio without its songs would stop after the first one.
         (list.kind != Kind::Radio || tracks.next.is_none(), parts)
      },
   };
   let mut parts = vec![head(scene, list, can_play || list.kind == Kind::Artist)];
   parts.extend(content);
   parts
}
