//! The window, it looks like the big Spotify player.
//!
//! ```text
//! who hears it       | search field |                        close
//! lists, folders     | cover, name, plus, menu, random button
//!                    | number, name, keys, volume, length, heart, menu
//! note               | ...
//! the sound that plays | stop, bar | your own volume
//! ```

mod actions;
mod bar;
mod head;
mod lists;
mod small;
mod sounds;

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
   JustifyVal,
   LengthVal,
   OverflowVal,
   PositionVal,
};

use super::{
   board::{
      self,
      List,
      Named,
      Popup,
      Sound,
      board,
   },
   player::{
      self,
      Now,
   },
   status::{
      self,
      Status,
   },
   texts::say,
   typing,
};
use crate::plugins::{
   api::{
      Ui,
      UiAction,
      UiColor,
   },
   spotify_player::{
      kit::{
         BETWEEN,
         Corner,
         FULL,
         Field,
         Font,
         GREEN,
         RED,
         Typing,
         ZERO,
         boxed,
         centered,
         cross,
         edges,
         field,
         height_of_menu,
         icon,
         line_around,
         over_everything,
         panel,
         px,
         radius,
         rest,
         round,
         toast,
         words,
      },
      parts::{
         Glyph,
         GlyphButton,
         Layer,
         Panel,
         Part,
      },
      scroll,
   },
};

pub(super) use actions::*;
pub(super) use small::{
   FOLDER_CHOICES,
   SOUND_CHOICES,
};

/// How high a menu with so many rows is.
pub(super) fn menu_height(rows: usize) -> f32 {
   height_of_menu(rows)
}

const WIDTH: f32 = 1080.0;
const HEIGHT: f32 = 740.0;
/// Share of Discord's window that it may use.
const SHARE: f32 = 0.94;
const LISTS: f32 = 264.0;
const SEARCH: f32 = 420.0;

const SEARCH_FIELD: Field = Field {
   hint:   "Search all sounds",
   glyph:  Glyph::Search,
   height: 42.0,
   focus:  FOCUS,
   clear:  CLEAR,
};

/// Everything that decides how the window looks right now.
struct Scene {
   /// Every list with the number of sounds in it.
   lists:      Vec<(List, usize)>,
   opened:     List,
   /// With their positions in all sounds.
   sounds:     Vec<(usize, Sound)>,
   folders:    Vec<String>,
   query:      String,
   naming:     Option<(Named, Typing)>,
   popup:      Option<(Popup, Option<Corner>)>,
   dragged:    Option<usize>,
   /// Names of keys that another program has.
   taken:      Vec<String>,
   listens:    bool,
   own_volume: u16,
   now:        Option<Now>,
   /// How wide the part with the sounds is.
   width:      f32,
}

impl Scene {
   fn new() -> Option<Self> {
      let now = player::now();
      let board = board();
      if !board.is_open {
         return None;
      }
      let lists = board.lists().into_iter().map(|list| (list.clone(), board.positions(&list).len()));
      let sounds = board.shown().into_iter().map(|index| (index, board.sound(&board.files.sounds[index])));
      let window = scroll::window().map_or(WIDTH, |[screen, _]| (screen * SHARE).min(WIDTH));
      let mut scene = Self {
         lists: lists.collect(),
         opened: board.list.clone(),
         sounds: sounds.collect(),
         folders: board.files.folders.clone(),
         query: board.query.clone(),
         naming: None,
         popup: board.popup.clone(),
         dragged: board.dragged,
         taken: board.taken.iter().map(|keys| keys.name()).collect(),
         listens: board.saved.listens,
         own_volume: board.saved.own_volume,
         now,
         // One pixel for the line on both sides.
         width: window - LISTS - 3.0 * BETWEEN - 2.0,
      };
      let naming = board.naming.clone();
      drop(board);
      scene.naming = naming.map(|(named, text)| (named, typing::state(&text, true)));
      Some(scene)
   }

   const fn is_searching(&self) -> bool {
      !self.query.is_empty()
   }

   /// The text field, if this gets a new name right now.
   fn naming(&self, named: &Named) -> Option<&Typing> {
      self.naming.as_ref().filter(|(other, _)| other == named).map(|(_, typing)| typing)
   }
}

/// The button in Discord that opens the window. It's green while something plays.
pub(super) fn open_button() -> Ui {
   let color = if player::now().is_some() { GREEN } else { UiColor::Muted };
   Part::GlyphButton(GlyphButton {
      glyph: Glyph::Soundboard,
      icon: "VoiceNormal",
      fallback: "♪",
      tooltip: "Soundboard".to_owned(),
      size: 32.0,
      color,
      action: UiAction::new(OPEN, 0),
   })
   .into()
}

/// `None` if it's closed.
pub(crate) fn window() -> Option<Ui> {
   let scene = Scene::new()?;
   let middle = ElementStyle {
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      column_gap: px(BETWEEN),
      min_height: ZERO,
      width: FULL,
      ..ElementStyle::default()
   };
   let mut rows = vec![
      top_row(&scene),
      boxed(panel(middle, vec![lists::lists(&scene), sounds::sounds(&scene)])),
      bar::bar(&scene),
   ];
   rows.extend(board::notice().map(|text| toast(&text)));
   let look = ElementStyle {
      position: Some(PositionVal::Relative),
      flex_direction: Some(FlexDir::Column),
      row_gap: px(BETWEEN),
      padding: edges(BETWEEN, BETWEEN, BETWEEN, BETWEEN),
      width: px(WIDTH),
      height: px(HEIGHT),
      max_width: Some(LengthVal::Fraction(SHARE)),
      max_height: Some(LengthVal::Fraction(0.92)),
      corner_radii: round(radius::WINDOW),
      border_widths: line_around(),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   let window = Panel {
      layer: Some(Layer::Window),
      ..panel(look, rows)
   };
   let shade = Panel {
      layer: Some(Layer::Shade),
      press: Some(UiAction::new(CLOSE, 0)),
      ..panel(over_everything(), Vec::new())
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(JustifyVal::Center),
      ..over_everything()
   };
   let mut layers = vec![boxed(shade), boxed(window)];
   layers.extend(scene.popup.iter().flat_map(|(popup, corner)| small::popup(&scene, popup, *corner)));
   Some(boxed(panel(look, layers)))
}

fn top_row(scene: &Scene) -> Ui {
   let search = ElementStyle {
      width: px(SEARCH),
      flex_shrink: Some(1.0),
      ..ElementStyle::default()
   };
   let hint = Field {
      hint: say(SEARCH_FIELD.hint),
      ..SEARCH_FIELD
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   let beside = (scene.width + LISTS - SEARCH) / 2.0;
   boxed(panel(look, vec![
      rest(Some(who_hears_it(beside - 40.0)), JustifyVal::Start),
      boxed(panel(search, vec![field(&typing::state(&scene.query, false), &hint)])),
      rest(Some(cross(say("Close"), CLOSE, 0, 32.0)), JustifyVal::End),
   ]))
}

/// A colored dot with a few words.
fn who_hears_it(width: f32) -> Ui {
   let (color, text) = match status::current() {
      Status::NoCall => (UiColor::Muted, "No call, only you hear it"),
      Status::Muted => (RED, "You're muted, only you hear it"),
      Status::Ready => (GREEN, "Everybody in the call hears it"),
      Status::UnknownDiscord => (RED, "Doesn't work with this Discord yet"),
      Status::Failed => (RED, "Can't get into Discord's voice"),
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(8.0),
      padding: edges(0.0, 0.0, 0.0, 12.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      boxed(centered(12.0, icon(Glyph::Circle, 10.0, color))),
      words(say(text), Font::SMALL, width, UiColor::Muted),
   ]))
}
