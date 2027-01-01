//! The first thing that the search has found, large and above everything else.

use phencord_themes::{
   AlignVal,
   ElementStyle,
};

use super::{
   super::{
      super::{
         language::say,
         library::{
            BEST_RESULT,
            Item,
            Kind,
         },
         parts::Panel,
      },
      style::{
         FULL,
         boxed,
         edges,
         panel,
         px,
         round,
      },
      tokens::{
         Font,
         SPACE,
         ground,
         radius,
      },
   },
   Scene,
   home::{
      Card,
      name_of,
      picture,
      play,
   },
   pieces::{
      column,
      heading,
      words,
   },
   room::MARGIN,
   scroller::Row,
};
use crate::plugins::api::UiColor;

const HEADING: f32 = 48.0;
const COVER: f32 = 92.0;
const HEIGHT: f32 = COVER + 2.0 * SPACE + 8.0;
const PLAY: f32 = 48.0;

/// The heading and the card, nothing if there is no such result.
pub(super) fn best<'a>(scene: &'a Scene<'a>) -> Vec<Row<'a>> {
   let width = scene.room.songs;
   let Some(item) = scene.shelf.item(BEST_RESULT) else {
      return Vec::new();
   };
   let result = Row::new(HEIGHT, move |is_hovered| {
      let card = Card::new(item, BEST_RESULT);
      let (name, color) = name_of(scene, item);
      let (kind, by) = match item {
         Item::Song(track) => ("Song", track.artist.as_str()),
         Item::List(list) => {
            let kind = match list.kind {
               Kind::Album => "Album",
               Kind::Artist => "Artist",
               Kind::Show => "Podcast",
               Kind::Radio => "Radio",
               Kind::Liked | Kind::Playlist => "Playlist",
            };
            (kind, list.by.as_str())
         },
         Item::Search(_) => ("", ""),
      };
      let about = if by.is_empty() { kind.to_owned() } else { format!("{kind} · {by}") };
      let space = width - COVER - PLAY - 4.0 * SPACE - 2.0 * MARGIN;
      let look = ElementStyle {
         align_items: Some(AlignVal::Center),
         column_gap: px(SPACE),
         width: FULL,
         height: px(COVER + 2.0 * SPACE),
         padding: edges(SPACE, SPACE, SPACE, SPACE),
         corner_radii: round(radius::PANE),
         ..ElementStyle::default()
      };
      boxed(Panel {
         press: Some(card.open),
         right_press: card.menu,
         tells_place: true,
         ground: Some((UiColor::Muted, if is_hovered { ground::CHOSEN } else { ground::HOVER })),
         ..panel(look, vec![
            picture(scene, item, COVER),
            column(vec![
               words(name, Font::HUGE, space, color),
               words(&about, Font::TEXT, space, UiColor::Muted),
            ]),
            play(scene, &card, PLAY),
         ])
      })
   });
   vec![Row::new(HEADING, move |_| heading(say("Top result"), width)), result]
}
