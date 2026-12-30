//! What you have searched for before. It's there while the search field is empty
//! and somebody has clicked into it. Below that is what you played, because Spotify
//! does tell that for all devices.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
};

use super::{
   super::{
      super::{
         language::say,
         library::{
            Item,
            Kind,
            home::Part,
            is_searched,
            place,
         },
         parts::Glyph,
         scroll,
      },
      FORGET,
      FORGET_ALL,
      LEAVE_RECENT,
      MENU_ITEM,
      OPEN_ITEM,
      PLAY_ITEM,
      style::{
         FULL,
         boxed,
         edges,
         panel,
         px,
      },
      tokens::{
         Font,
         GREEN,
         radius,
      },
   },
   Scene,
   pieces::{
      centered,
      column,
      cover_with_button,
      ground_of,
      heading,
      icon,
      list_cover,
      picture,
      playable_cover,
      rest,
      row,
      small_button,
      song_row,
      words,
   },
   scroller::{
      Row,
      scroller,
   },
   search::cross,
   states::{
      button,
      paragraph,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const COVER: f32 = 44.0;
const ROW: f32 = COVER + 12.0;
const FOOTER: f32 = 64.0;
const HEADING: f32 = 48.0;

pub(super) fn recent(scene: &Scene<'_>) -> Vec<Ui> {
   let shelf = scene.shelf;
   let width = scene.room.songs;
   let mut rows = entries(scene, 0, &shelf.history);
   if rows.is_empty() {
      rows.push(Row::new(FOOTER, move |_| {
         let about = "Nothing here yet. What you search for in this player shows up here";
         footer(paragraph(about, Font::SMALL, width - 60.0, UiColor::Muted))
      }));
   } else {
      rows.push(Row::new(FOOTER, |_| footer(button("Clear recent searches", UiAction::new(FORGET_ALL, 0)))));
   }
   let played = shelf.home.items(Part::Recent);
   if !played.is_empty() {
      let part = Part::ALL.iter().position(|part| *part == Part::Recent).unwrap_or(0);
      rows.push(Row::new(HEADING, move |_| heading("Recently played on all your devices", width - 16.0)));
      rows.extend(entries(scene, part + 1, played));
   }
   let head = ElementStyle {
      align_items: Some(AlignVal::Center),
      width: FULL,
      height: px(HEADING),
      padding: edges(0.0, 8.0, 0.0, 8.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let head = boxed(panel(head, vec![
      heading("Recent searches", width - 80.0),
      rest(Some(cross("Close", LEAVE_RECENT, 0, 28.0)), JustifyVal::End),
   ]));
   vec![head, scroller(scene, scroll::SONGS, 0.0, "phencord-player-recent", &rows)]
}

/// For `row` see [`place`].
fn entries<'a>(scene: &'a Scene<'a>, row: usize, items: &'a [Item]) -> Vec<Row<'a>> {
   let items = items.iter().enumerate();
   items
      .map(|(index, item)| Row::new(ROW, move |is_hovered| entry(scene, item, place(row, index), is_hovered)))
      .collect()
}

fn footer(child: Ui) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      height: FULL,
      padding: edges(0.0, 8.0, 0.0, 8.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![child]))
}

/// Cover of a song or list. While the mouse is there it can be played.
fn cover(scene: &Scene<'_>, item: &Item, place: u64, is_hovered: bool) -> Ui {
   let shelf = scene.shelf;
   let play = UiAction::new(PLAY_ITEM, place);
   match item {
      Item::Song(track) => {
         let cover = picture(shelf.cover(track.cover_url.as_ref()), COVER, radius::COVER);
         let is_playing = scene.comes_from(item) && scene.now.is_some_and(|now| now.song().is_playing);
         if is_hovered { cover_with_button(cover, COVER, radius::COVER, is_playing, play) } else { cover }
      },
      Item::List(list) if is_hovered => playable_cover(scene, list, COVER, play),
      Item::List(list) => list_cover(shelf, list, COVER),
      Item::Search(_) => boxed(centered(COVER, icon(Glyph::Search, 20.0, UiColor::Muted))),
   }
}

fn entry(scene: &Scene<'_>, item: &Item, place: u64, is_hovered: bool) -> Ui {
   let (name, kind, by) = match item {
      Item::Song(track) => (track.title.as_str(), "Song", track.artist.as_str()),
      Item::List(list) => {
         let kind = match list.kind {
            Kind::Album => "Album",
            Kind::Artist => "Artist",
            Kind::Liked | Kind::Playlist => "Playlist",
         };
         (list.title(), kind, list.by.as_str())
      },
      Item::Search(words) => (words.as_str(), say("Search"), ""),
   };
   let width = scene.room.songs - 150.0;
   let about = if by.is_empty() { kind.to_owned() } else { format!("{kind} · {by}") };
   let color = if scene.comes_from(item) { GREEN } else { UiColor::Strong };
   let mut parts = vec![
      cover(scene, item, place, is_hovered),
      column(vec![
         words(name, Font::TITLE, width, color),
         words(&about, Font::SMALL, width, UiColor::Muted),
      ]),
   ];
   if is_searched(place) {
      parts.push(small_button(Glyph::Cross, UiColor::Muted, UiAction::new(FORGET, place)));
   }
   let (open, ground) = (UiAction::new(OPEN_ITEM, place), ground_of(false, is_hovered));
   match item {
      Item::Song(_) => song_row(open, UiAction::new(MENU_ITEM, place), ground, parts),
      _ => row(open, ground, parts),
   }
}
