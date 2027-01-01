//! The home page: your lists at the top, and rows of cards below them.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   FlexDir,
   JustifyVal,
   PositionVal,
};

use super::{
   super::{
      super::{
         language::{
            say,
            say_with,
         },
         library::{
            Item,
            Kind,
            home::Part,
            place,
         },
         parts::{
            Glyph,
            Panel,
         },
         scroll,
      },
      MENU_ITEM,
      OPEN_ITEM,
      PLAY_ITEM,
      SHOW_ALL,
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
         BETWEEN,
         Font,
         GREEN,
         ground,
         radius,
      },
   },
   Scene,
   pieces::{
      centered,
      column,
      heading,
      icon,
      list_cover,
      rest,
      round_button,
      sized_picture,
      words,
   },
   room::MARGIN,
   scroller::{
      Row,
      scroller,
   },
   states::{
      empty,
      loading,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const GREETING: f32 = 60.0;
pub(super) const HEADING: f32 = 48.0;
const TILE: f32 = 52.0;
/// There are as many next to each other as fit with this width.
const MIN_TILE: f32 = 190.0;
const MIN_CARD: f32 = 126.0;
/// Around the cover of a card.
const PADDING: f32 = 10.0;
const TEXTS: f32 = 48.0;
const PLAY: f32 = 38.0;

const fn name(part: Part) -> &'static str {
   match part {
      Part::Tiles => "",
      Part::MadeForYou => "Made for you",
      Part::Suggestions => "Songs you could like",
      Part::Recent => "Recently played",
      Part::TopArtists => "Your top artists this month",
      Part::TopSongs => "Your top songs this month",
      Part::News => "New from your artists",
   }
}

/// How wide the things in a row are, and how many fit.
#[derive(Clone, Copy)]
pub(super) struct Grid {
   pub(super) count: usize,
   pub(super) width: f32,
}

impl Grid {
   /// For cards in the middle.
   pub(super) fn of_cards(scene: &Scene<'_>) -> Self {
      Self::new(scene.room.songs - 2.0 * MARGIN, MIN_CARD)
   }

   /// How high a row of cards is.
   pub(super) const fn height(self) -> f32 {
      self.width + TEXTS + BETWEEN
   }

   fn new(space: f32, min: f32) -> Self {
      let count = ((space + BETWEEN) / (min + BETWEEN)).max(1.0) as usize;
      Self {
         count,
         width: (space + BETWEEN) / count as f32 - BETWEEN,
      }
   }

   /// The one that the mouse is on, if it's in this row.
   pub(super) fn hovered(self, is_hovered: bool) -> Option<usize> {
      let space = self.count as f32 * (self.width + BETWEEN) - BETWEEN + 2.0 * MARGIN;
      let x = scroll::across().filter(|_| is_hovered)? * space - MARGIN;
      Some((x / (self.width + BETWEEN)) as usize)
   }
}

pub(super) fn home(scene: &Scene<'_>) -> Ui {
   let shelf = scene.shelf;
   let width = scene.room.songs;
   let space = width - 2.0 * MARGIN;
   let greeting = shelf.profile.as_ref().map_or_else(
      || say("Welcome back").to_owned(),
      |profile| say_with("Welcome back, {}", &profile.name),
   );
   let mut rows = vec![Row::new(GREETING, move |_| title(&greeting, width))];
   let before = rows.len();
   for (index, part, items) in shelf.home.parts() {
      let tiles = part == Part::Tiles;
      let grid = Grid::new(space, if tiles { MIN_TILE } else { MIN_CARD });
      let height = if tiles { TILE + BETWEEN } else { grid.height() };
      let is_expanded = tiles || shelf.expanded == Some(part);
      if !tiles {
         let more = (items.len() > grid.count).then_some(is_expanded);
         let press = UiAction::new(SHOW_ALL, index as u64);
         rows.push(Row::new(HEADING, move |_| head(name(part), more, press, width)));
      }
      let lines = items.chunks(grid.count).take(if is_expanded { usize::MAX } else { 1 });
      for (line, items) in lines.enumerate() {
         let first = line * grid.count;
         rows.push(Row::new(height, move |is_hovered| {
            let hovered = grid.hovered(is_hovered);
            let cards = items.iter().enumerate().map(|(column, item)| {
               let place = place(index + 1, first + column);
               if tiles {
                  return tile(scene, item, place, grid.width, hovered == Some(column));
               }
               card(scene, &Card::new(item, place), grid.width, hovered == Some(column))
            });
            line_of(cards.collect())
         }));
      }
   }
   if rows.len() > before {
      return scroller(scene, scroll::SONGS, 0.0, "phencord-player-home", &rows);
   }
   if shelf.home.is_loading() {
      return loading(8, 44.0, width);
   }
   let about = "Listen to some music, or sign in on the left";
   empty(Glyph::Home, "Nothing here yet", about, width)
}

fn title(text: &str, width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      height: FULL,
      padding: edges(4.0, 8.0, 0.0, 8.0),
      ..ElementStyle::default()
   };
   let font = Font {
      size: 24.0,
      height: 32.0,
      weight: 800.0,
   };
   boxed(panel(look, vec![words(text, font, width - 4.0 * MARGIN, UiColor::Strong)]))
}

/// `is_expanded` is `None` if there is nothing more to show.
pub(super) fn head(name: &str, is_expanded: Option<bool>, press: UiAction, width: f32) -> Ui {
   let more = is_expanded.map(|is_expanded| {
      let text = say(if is_expanded { "Show less" } else { "Show all" });
      let look = ElementStyle {
         padding: edges(24.0, 8.0, 6.0, 8.0),
         ..ElementStyle::default()
      };
      boxed(Panel {
         press: Some(press),
         ..panel(look, vec![words(text, Font::SMALL, 160.0, UiColor::Muted)])
      })
   });
   let look = ElementStyle {
      width: FULL,
      height: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![heading(name, width - 180.0), rest(more, JustifyVal::End)]))
}

pub(super) fn line_of(cards: Vec<Ui>) -> Ui {
   let look = ElementStyle {
      column_gap: px(BETWEEN),
      width: FULL,
      height: FULL,
      padding: edges(0.0, 0.0, BETWEEN, 0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, cards))
}

/// Something with a cover, and what the clicks on it do.
pub(super) struct Card<'a> {
   pub(super) item:  &'a Item,
   /// The second line.
   pub(super) about: &'a str,
   pub(super) open:  UiAction,
   pub(super) play:  UiAction,
   pub(super) menu:  Option<UiAction>,
}

impl<'a> Card<'a> {
   /// For `place` see [`place`].
   pub(super) fn new(item: &'a Item, place: u64) -> Self {
      let about = match item {
         Item::Song(track) => &track.artist,
         Item::List(list) if list.kind == Kind::Artist => "Artist",
         Item::List(list) => &list.by,
         Item::Search(_) => "",
      };
      Self {
         item,
         about,
         open: UiAction::new(OPEN_ITEM, place),
         play: UiAction::new(PLAY_ITEM, place),
         menu: (!matches!(item, Item::Search(_))).then(|| UiAction::new(MENU_ITEM, place)),
      }
   }

   fn clickable(&self, ground: Option<f32>, look: ElementStyle, parts: Vec<Ui>) -> Ui {
      boxed(Panel {
         press: Some(self.open),
         right_press: self.menu,
         tells_place: self.menu.is_some(),
         ground: ground.map(|ground| (UiColor::Muted, ground)),
         ..panel(look, parts)
      })
   }
}

pub(super) fn picture(scene: &Scene<'_>, item: &Item, side: f32) -> Ui {
   match item {
      Item::Song(track) => sized_picture(scene.shelf, track.cover_url.as_ref(), side, radius::COVER),
      Item::List(list) => list_cover(scene.shelf, list, side),
      Item::Search(_) => boxed(centered(side, icon(Glyph::Search, 20.0, UiColor::Muted))),
   }
}

/// Green while the music comes from it.
pub(super) fn name_of<'a>(scene: &Scene<'_>, item: &'a Item) -> (&'a str, UiColor) {
   let name = match item {
      Item::Song(track) => &track.title,
      Item::List(list) => list.title(),
      Item::Search(words) => words,
   };
   (name, if scene.comes_from(item) { GREEN } else { UiColor::Strong })
}

pub(super) fn play(scene: &Scene<'_>, card: &Card<'_>, side: f32) -> Ui {
   let item = card.item;
   let is_playing = scene.comes_from(item) && scene.now.is_some_and(|now| now.song().is_playing);
   let glyph = if is_playing { Glyph::Pause } else { Glyph::Play };
   round_button(glyph, side, GREEN, card.play)
}

/// Cover and name next to each other.
fn tile(scene: &Scene<'_>, item: &Item, place: u64, width: f32, is_hovered: bool) -> Ui {
   let card = Card::new(item, place);
   let (name, color) = name_of(scene, item);
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(10.0),
      width: px(width),
      height: px(TILE),
      padding: edges(0.0, 8.0, 0.0, 0.0),
      corner_radii: round(radius::COVER),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let space = width - TILE - 24.0 - if is_hovered { 40.0 } else { 0.0 };
   let mut parts = vec![
      picture(scene, item, TILE),
      column(vec![words(name, Font { weight: 700.0, ..Font::BUTTON }, space, color)]),
   ];
   if is_hovered {
      parts.push(play(scene, &card, 32.0));
   }
   let ground = if is_hovered { ground::EMPTY } else { ground::HOVER };
   card.clickable(Some(ground), look, parts)
}

/// Cover with the name below it.
pub(super) fn card(scene: &Scene<'_>, card: &Card<'_>, width: f32, is_hovered: bool) -> Ui {
   let side = width - 2.0 * PADDING;
   let (name, color) = name_of(scene, card.item);
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      position: Some(PositionVal::Relative),
      width: px(width),
      height: FULL,
      padding: edges(PADDING, PADDING, 0.0, PADDING),
      corner_radii: round(radius::ROW),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let mut parts = vec![
      picture(scene, card.item, side),
      space(),
      words(name, Font { weight: 600.0, ..Font::BUTTON }, side, color),
      words(card.about, Font::TINY, side, UiColor::Muted),
   ];
   if is_hovered {
      let corner = ElementStyle {
         position: Some(PositionVal::Absolute),
         inset: EdgeLengths {
            top: px(PADDING + side - PLAY - 6.0),
            right: px(PADDING + 6.0),
            ..EdgeLengths::default()
         },
         ..ElementStyle::default()
      };
      parts.push(boxed(panel(corner, vec![play(scene, card, PLAY)])));
   }
   card.clickable(is_hovered.then_some(ground::HOVER), look, parts)
}

fn space() -> Ui {
   let look = ElementStyle {
      height: px(BETWEEN),
      width: ZERO,
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, Vec::new()))
}
