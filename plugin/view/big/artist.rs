//! What an artist has made, below their songs. Like in Spotify the albums, the singles and
//! the songs on albums of others are in parts of their own.

use super::{
   super::{
      super::{
         library::{
            Item,
            Release,
         },
         parts::Glyph,
      },
      LIST_MENU_FOUND,
      OPEN_FOUND,
      PLAY_FOUND,
      SHOW_SECTION,
      SHOW_SONGS,
      tokens::Font,
   },
   Scene,
   home::{
      Card,
      Grid,
      HEADING,
      card,
      head,
      line_of,
   },
   pieces::{
      centered,
      ground_of,
      icon,
      row,
      words,
   },
   rows::ROW,
   scroller::Row,
};
use crate::plugins::api::{
   UiAction,
   UiColor,
};

const fn name(release: Release) -> &'static str {
   match release {
      Release::Album => "Albums",
      Release::Single => "Singles and EPs",
      Release::Guest => "Appears on",
   }
}

/// Shows all songs or only the first ones. `None` if there aren't more.
pub(super) fn more_songs<'a>(scene: &'a Scene<'a>) -> Option<Row<'a>> {
   let shelf = scene.shelf;
   let is_open = !shelf.hides_songs();
   let has_more = shelf.tracks().len() > shelf.songs_shown();
   (is_open || has_more).then(|| {
      Row::new(ROW, move |is_hovered| {
         let (glyph, text) = if is_open { (Glyph::ArrowUp, "Show fewer songs") } else { (Glyph::ArrowDown, "Show more songs") };
         let text = words(super::say(text), Font::BUTTON, 300.0, UiColor::Strong);
         let sign = super::boxed(centered(28.0, icon(glyph, 14.0, UiColor::Muted)));
         row(UiAction::new(SHOW_SONGS, 0), ground_of(false, is_hovered), vec![sign, text])
      })
   })
}

pub(super) fn sections<'a>(scene: &'a Scene<'a>) -> Vec<Row<'a>> {
   let width = scene.room.songs;
   let grid = Grid::of_cards(scene);
   let mut rows = Vec::new();
   // The position in `Shelf::results`.
   let mut first = 0;
   for (index, section) in scene.shelf.sections().iter().enumerate() {
      let start = first;
      first += section.items.len();
      if section.items.is_empty() {
         continue;
      }
      let has_more = section.items.len() > grid.count || section.next.is_some();
      let press = UiAction::new(SHOW_SECTION, index as u64);
      rows.push(Row::new(HEADING, move |_| {
         head(name(section.release), has_more.then_some(section.is_open), press, width)
      }));
      let lines = section.items.chunks(grid.count).take(if section.is_open { usize::MAX } else { 1 });
      for (line, lists) in lines.enumerate() {
         let start = start + line * grid.count;
         rows.push(Row::new(grid.height(), move |is_hovered| {
            let hovered = grid.hovered(is_hovered);
            let cards = lists.iter().enumerate().map(|(column, list)| {
               let place = (start + column) as u64;
               let about = match section.release {
                  Release::Guest if !list.by.is_empty() && !list.about.is_empty() => {
                     format!("{} · {}", list.about, list.by)
                  },
                  _ => list.about.clone(),
               };
               let album = Card {
                  item:  &Item::List(list.clone()),
                  about: &about,
                  open:  UiAction::new(OPEN_FOUND, place),
                  play:  UiAction::new(PLAY_FOUND, place),
                  menu:  Some(UiAction::new(LIST_MENU_FOUND, place)),
               };
               card(scene, &album, grid.width, hovered == Some(column))
            });
            line_of(cards.collect())
         }));
      }
   }
   rows
}
