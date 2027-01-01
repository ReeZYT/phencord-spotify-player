//! Your playlists, albums and artists on the left.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
};

use super::{
   super::{
      super::{
         account::Status,
         dragging,
         language::say,
         library::{
            self,
            Filter,
            Kind,
            List,
            Load,
            OwnSort,
         },
         parts::{
            Glyph,
            Panel,
         },
         preferences,
         scroll,
      },
      CLEAR_LIBRARY,
      LIBRARY,
      LIST_MENU,
      NEW_LIST,
      OPEN_LIST,
      OWN_FILTER,
      OWN_SORT,
      PLAY_LIST,
      SIGN_IN,
      buttons::button,
      style::{
         FULL,
         ZERO,
         boxed,
         edges,
         panel,
         px,
         round,
      },
      tokens::{
         Font,
         GREEN,
         radius,
      },
   },
   Scene,
   chips::small_chips,
   pane,
   pieces::{
      centered,
      column,
      ground_of,
      heading,
      icon,
      line_around,
      list_cover,
      plain_row,
      playable_cover,
      rest,
      round_button,
      row,
      small_button,
      words,
   },
   scroller::{
      Row,
      scroller,
   },
   search::{
      Field,
      field,
      typing_in,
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

pub(super) const COVER: f32 = 44.0;
pub(super) const ROW: f32 = COVER + 12.0;
/// Everything next to the name: cover, sign and space.
const REST: f32 = 116.0;

pub(super) fn lists(scene: &Scene<'_>) -> Ui {
   let shelf = scene.shelf;
   let room = scene.room;
   let content = match shelf.own() {
      Load::Loading => loading(6, COVER, room.lists),
      Load::Failed(_) if room.is_narrow => loading(0, COVER, room.lists),
      Load::Failed(why) => failed(why, room.lists),
      Load::Ready(lists) if lists.is_empty() => nothing(shelf.shown, room.lists),
      Load::Ready(_) if shelf.own_order().is_empty() => {
         empty(Glyph::Search, "Nothing found", "Try other words or another filter", room.lists)
      },
      Load::Ready(lists) => {
         let opened = shelf.opened.as_ref().filter(|_| !shelf.is_searching());
         let opened = opened.map(|(list, _)| list);
         let is_held = dragging::is_held();
         let rows = shelf.own_order().into_iter().map(|position| {
            let list = &lists[position];
            let index = position as u64;
            Row::new(ROW, move |is_hovered| {
               let action = UiAction::new(OPEN_LIST, index);
               // Only your own playlists take the songs that are held.
               let takes_songs = is_held && shelf.can_change(list);
               let ground = if takes_songs && is_hovered {
                  Some((GREEN, 0.35))
               } else {
                  ground_of(opened == Some(list), is_hovered && !is_held)
               };
               // The opened playlist has 0 there.
               let menu = UiAction::new(LIST_MENU, index + 1);
               let with_menu = |row: Panel| {
                  let look = ElementStyle {
                     opacity: (is_held && !takes_songs).then_some(0.4),
                     ..row.look.clone()
                  };
                  boxed(Panel {
                     look,
                     right_press: Some(menu),
                     tells_place: true,
                     ..row
                  })
               };
               if room.is_narrow {
                  return with_menu(only_cover(scene, list, action, ground));
               }
               let cover = if is_hovered && !is_held {
                  playable_cover(scene, list, COVER, UiAction::new(PLAY_LIST, index))
               } else {
                  list_cover(shelf, list, COVER)
               };
               with_menu(entry(scene, list, cover, action, ground, None, room.lists - REST))
            })
         });
         let name = format!("phencord-player-lists-{:?}", shelf.shown);
         scroller(scene, scroll::LISTS, room.lists, &name, &rows.collect::<Vec<_>>())
      },
   };
   let mut parts = Vec::new();
   if !room.is_narrow {
      parts.push(top(scene));
      parts.push(small_chips(&Filter::OWN, shelf.shown, OWN_FILTER));
      parts.push(tools(scene));
   }
   parts.push(content);
   parts.extend(login(shelf.account).filter(|_| !room.is_narrow));
   let look = ElementStyle {
      width: px(room.lists),
      flex_shrink: Some(0.0),
      padding: edges(if room.is_narrow { 8.0 } else { 0.0 }, 0.0, 0.0, 0.0),
      ..ElementStyle::default()
   };
   pane(look, parts)
}

/// The name, and a plus for a new playlist.
fn top(scene: &Scene<'_>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      width: FULL,
      padding: edges(8.0, 8.0, 0.0, 8.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let plus = scene.shelf.can_add().then(|| button(NEW_LIST, 0, Glyph::Plus, "New playlist", false, 30.0));
   boxed(panel(look, vec![
      heading("Your Library", scene.room.lists - 40.0),
      rest(plus, JustifyVal::End),
   ]))
}

const FIELD: Field = Field {
   hint:   "Search in your library",
   glyph:  Glyph::Search,
   height: 30.0,
   focus:  LIBRARY,
   clear:  CLEAR_LIBRARY,
};

/// Finds one of your lists, and sorts them.
fn tools(scene: &Scene<'_>) -> Ui {
   let typing = typing_in(scene, library::Field::Library, &scene.shelf.own_query);
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(4.0),
      width: FULL,
      padding: edges(0.0, 8.0, 6.0, 8.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let around = ElementStyle {
      flex_grow: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   let color = if preferences::current().own_sort == OwnSort::Spotify { UiColor::Muted } else { GREEN };
   boxed(panel(look, vec![
      boxed(panel(around, vec![field(&typing, &FIELD)])),
      small_button(Glyph::Sort, color, UiAction::new(OWN_SORT, 0)),
   ]))
}

fn nothing(shown: Filter, width: f32) -> Ui {
   match shown {
      Filter::Albums => empty(Glyph::Disc, "No albums", "Albums you save in Spotify show up here", width),
      Filter::Artists => empty(Glyph::Person, "No artists", "Artists you follow in Spotify show up here", width),
      Filter::Podcasts => empty(Glyph::Headphones, "No podcasts", "Podcasts you follow in Spotify show up here", width),
      _ => empty(Glyph::Queue, "No playlists", "Playlists you make in Spotify show up here", width),
   }
}

/// How to get the permission to change playlists, if a client id is there.
fn login(account: Status) -> Option<Ui> {
   let button = |text: &str| {
      let text = words(say(text), Font::BUTTON, 230.0, GREEN);
      row(UiAction::new(SIGN_IN, 0), None, vec![text])
   };
   let content = match account {
      Status::Off | Status::SignedIn => return None,
      Status::WrongId => words(say("The client ID looks wrong"), Font::TEXT, 230.0, UiColor::Muted),
      Status::SignedOut => button("Sign in to Spotify"),
      // Another click opens the browser again.
      Status::Waiting => button("Waiting for your browser"),
      Status::Outdated => button("Sign in again to see more"),
      Status::Failed => button("That didn't work, try again"),
   };
   let look = ElementStyle {
      padding: edges(4.0, 8.0, 8.0, 8.0),
      height: px(44.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   Some(boxed(panel(look, vec![content])))
}

/// For narrow windows. The playing one has a green line around it.
fn only_cover(scene: &Scene<'_>, list: &List, action: UiAction, ground: Option<(UiColor, f32)>) -> Panel {
   let mut around = centered(COVER + 6.0, list_cover(scene.shelf, list, COVER - 2.0));
   around.look.corner_radii = round(radius::ROW);
   around.look.border_widths = line_around();
   around.line = Some((GREEN, if scene.is_source(list) { 1.0 } else { 0.0 }));
   let mut button = Panel {
      press: Some(action),
      ground,
      ..centered(COVER + 10.0, boxed(around))
   };
   button.look.corner_radii = round(radius::ROW);
   button
}

/// Something with songs in it, the search results use this too. With `play` it has
/// its own button for that. `width` is for the name.
pub(super) fn entry(
   scene: &Scene<'_>,
   list: &List,
   cover: Ui,
   action: UiAction,
   ground: Option<(UiColor, f32)>,
   play: Option<UiAction>,
   width: f32,
) -> Panel {
   let kind = match list.kind {
      Kind::Liked | Kind::Playlist => "Playlist",
      Kind::Album => "Album",
      Kind::Artist => "Artist",
      Kind::Show => "Podcast",
      Kind::Radio => "Radio",
   };
   let about = if list.by.is_empty() { kind.to_owned() } else { format!("{kind} · {}", list.by) };
   let is_playing = scene.is_playing(list);
   let color = if scene.is_source(list) { GREEN } else { UiColor::Strong };
   let about = if scene.shelf.is_pinned(list) {
      let look = ElementStyle {
         align_items: Some(AlignVal::Center),
         column_gap: px(4.0),
         ..ElementStyle::default()
      };
      boxed(panel(look, vec![
         icon(Glyph::Pin, 12.0, GREEN),
         words(&about, Font::SMALL, width - 16.0, UiColor::Muted),
      ]))
   } else {
      words(&about, Font::SMALL, width, UiColor::Muted)
   };
   let mut parts = vec![cover, column(vec![words(list.title(), Font::TITLE, width, color), about])];
   if let Some(play) = play {
      let glyph = if is_playing { Glyph::Pause } else { Glyph::Play };
      parts.push(round_button(glyph, 32.0, GREEN, play));
   } else if scene.is_source(list) {
      // The name can be only emoji, and those don't turn green.
      let color = if is_playing { GREEN } else { UiColor::Muted };
      parts.push(icon(Glyph::Volume, 18.0, color));
   }
   Panel {
      press: Some(action),
      ..plain_row(ground, parts)
   }
}
