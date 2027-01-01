//! The middle: the songs of the opened list, or what the search found. The other
//! pages have files of their own.

use phencord_themes::{
   ElementStyle,
   PositionVal,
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
            Tracks,
         },
         parts::{
            Glyph,
            Panel,
         },
         scroll,
      },
      FOUND_FILTER,
      LIST_MENU_FOUND,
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
   artist,
   best::best,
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
      list_cover,
      plain_row,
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
   side,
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
/// So many artists, albums and so on are shown together with the other ones.
const FIRST_LISTS: usize = 5;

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
      (Page::Lyrics, _) => side::big_lyrics(scene),
      _ => vec![home::home(scene)],
   };
   let look = ElementStyle {
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      // For the colors of the cover behind the lyrics.
      position: Some(PositionVal::Relative),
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
   if filter == Filter::All {
      rows.extend(best(scene));
   }
   if matches!(filter, Filter::All | Filter::Songs) && !found.tracks.is_empty() {
      rows.push(part_heading(scene, "Songs", Filter::Songs, found.tracks.len() > shelf.songs_shown()));
      rows.extend(track_rows(scene));
   }
   for part in [Filter::Artists, Filter::Albums, Filter::Playlists, Filter::Podcasts] {
      if filter == Filter::All || filter == part {
         rows.extend(result_rows(scene, part));
      }
   }
   if rows.is_empty() {
      return empty(Glyph::Search, "Nothing found", "Try other words or another filter", width);
   }
   if found.next.iter().any(|(next, _)| *next == filter) {
      // They are loaded by themselves if somebody scrolls down to this.
      rows.push(Row::new(ROW, move |_| {
         boxed(plain_row(None, vec![words(say("Loading more"), Font::BUTTON, 300.0, UiColor::Muted)]))
      }));
   }
   let name = format!("phencord-player-found-{filter:?}-{}", shelf.query);
   scroller(scene, scroll::SONGS, 0.0, &name, &rows)
}

/// The heading of one kind of results. `has_more` means that only some of them are shown.
fn part_heading<'a>(scene: &'a Scene<'a>, title: &'static str, part: Filter, has_more: bool) -> Row<'a> {
   let width = scene.room.songs;
   let index = Filter::FOUND.iter().position(|other| *other == part).unwrap_or(0);
   let press = UiAction::new(FOUND_FILTER, index as u64);
   let has_more = has_more && scene.shelf.found_shown == Filter::All;
   Row::new(HEADING, move |_| home::head(title, has_more.then_some(false), press, width))
}

/// Artists, albums or playlists with a heading, see `Shelf::results`.
fn result_rows<'a>(scene: &'a Scene<'a>, part: Filter) -> Vec<Row<'a>> {
   let width = scene.room.songs;
   let results = scene.shelf.results().into_iter().zip(0..);
   let results: Vec<_> = results.filter(|(list, _)| part.has(list.kind)).collect();
   let shown = if scene.shelf.found_shown == Filter::All { FIRST_LISTS } else { usize::MAX };
   let has_more = results.len() > shown;
   let rows: Vec<_> = results
      .into_iter()
      .take(shown)
      .map(|(list, index)| {
         Row::new(lists::ROW, move |is_hovered| {
            let action = UiAction::new(OPEN_FOUND, index);
            let play = UiAction::new(PLAY_FOUND, index);
            let cover = list_cover(scene.shelf, list, lists::COVER);
            boxed(Panel {
               right_press: Some(UiAction::new(LIST_MENU_FOUND, index)),
               tells_place: true,
               ..entry(scene, list, cover, action, ground_of(false, is_hovered), Some(play), width - 150.0)
            })
         })
      })
      .collect();
   let title = match part {
      Filter::Artists => "Artists",
      Filter::Albums => "Albums",
      Filter::Podcasts => "Podcasts",
      _ => "Playlists",
   };
   let title = (!rows.is_empty()).then(|| part_heading(scene, title, part, has_more));
   title.into_iter().chain(rows).collect()
}

fn opened(scene: &Scene<'_>, list: &List, tracks: &Load<Tracks>) -> Vec<Ui> {
   let shelf = scene.shelf;
   let width = scene.room.songs;
   let (can_play, content) = match tracks {
      Load::Loading => (false, vec![loading(8, COVER, width)]),
      Load::Failed(why) => (false, vec![failed(why, width)]),
      Load::Ready(tracks) if tracks.items.is_empty() && tracks.sections.is_empty() => {
         let about = "Search for a song and add it with the plus";
         (false, vec![empty(Glyph::Plus, "There are no songs in it", about, width)])
      },
      Load::Ready(tracks) => {
         let mut rows = track_rows(scene);
         let is_artist = list.kind == Kind::Artist;
         rows.extend(artist::more_songs(scene).filter(|_| is_artist));
         // The other songs of an artist are loaded as soon as somebody wants to see all.
         if tracks.next.is_some() && !shelf.hides_songs() {
            // They are loaded by themselves if somebody scrolls down to this. To sort or
            // find songs all of them are needed.
            let is_loading = scene.shelf.is_ordered() || list.kind == Kind::Radio;
            let text = if is_loading { "Loading the other songs" } else { "Show more" };
            rows.push(Row::new(ROW, move |is_hovered| {
               let more = words(say(text), Font::BUTTON, 300.0, UiColor::Strong);
               row(UiAction::new(MORE, 0), ground_of(false, is_hovered), vec![more])
            }));
         }
         rows.extend(artist::sections(scene));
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
