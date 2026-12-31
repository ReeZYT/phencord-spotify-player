//! The name of the opened list with its buttons.

use phencord_themes::{
   AlignVal,
   ElementStyle,
};

use super::{
   super::{
      board::{
         List,
         Named,
      },
      texts::say,
   },
   ADD,
   FOLDER_MENU,
   RANDOM,
   RENAME_OPENED,
   Scene,
   lists::{
      amount,
      cover,
      name_of,
   },
   sounds::name_field,
};
use crate::plugins::{
   api::{
      Ui,
      UiAction,
      UiColor,
   },
   spotify_player::{
      kit::{
         FULL,
         Font,
         GREEN,
         SMALL_BUTTON,
         SPACE,
         boxed,
         column,
         edges,
         line_button,
         panel,
         px,
         round_button,
         small_button,
         words,
      },
      parts::{
         Glyph,
         Panel,
      },
      text,
   },
};

const COVER: f32 = 96.0;
const RANDOM_BUTTON: f32 = 48.0;
/// The most that the button for new sounds needs.
const ADD_WIDTH: f32 = 160.0;

pub(super) fn head(scene: &Scene) -> Ui {
   let position = scene.lists.iter().position(|(list, _)| *list == scene.opened).unwrap_or(0) as u64;
   let folder = if let List::Folder(folder) = &scene.opened { Some(folder) } else { None };
   let folder = folder.filter(|_| !scene.is_searching());
   let menu = if folder.is_some() { SMALL_BUTTON + SPACE } else { 0.0 };
   let width = scene.width - COVER - ADD_WIDTH - RANDOM_BUTTON - menu - 5.0 * SPACE;
   let (kind, name) = if scene.is_searching() {
      ("Search", scene.query.clone())
   } else if folder.is_some() {
      ("Folder", name_of(&scene.opened))
   } else {
      ("Soundboard", name_of(&scene.opened))
   };
   let font = if text::fit(&name, Font::HUGE.size, width) == name { Font::HUGE } else { Font::LARGE };
   let title = match folder.and_then(|folder| scene.naming(&Named::Folder(folder.clone()))) {
      Some(typing) => name_field(typing, font),
      None => {
         // Only the name can be clicked, not the space next to it.
         let look = ElementStyle {
            align_self: Some(AlignVal::Start),
            ..ElementStyle::default()
         };
         boxed(Panel {
            press: folder.map(|_| UiAction::new(RENAME_OPENED, 0)),
            ..panel(look, vec![words(&name, font, width, UiColor::Strong)])
         })
      },
   };
   let lines = vec![
      words(say(kind), Font::SMALL, width, UiColor::Strong),
      title,
      words(&amount(scene.sounds.len()), Font::SMALL, width, UiColor::Muted),
   ];
   let glyph = scene.is_searching().then_some(Glyph::Search);
   let mut parts = vec![cover(&scene.opened, glyph, COVER), column(lines)];
   // New sounds can't be in the other lists.
   if scene.is_searching() || matches!(scene.opened, List::All | List::Folder(_)) {
      parts.push(line_button(say("Add sounds"), UiAction::new(ADD, 0)));
   }
   if folder.is_some() {
      parts.push(small_button(Glyph::Dots, UiColor::Muted, UiAction::new(FOLDER_MENU, position)));
   }
   if !scene.sounds.is_empty() {
      parts.push(round_button(Glyph::Shuffle, RANDOM_BUTTON, GREEN, UiAction::new(RANDOM, 0)));
   }
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(SPACE),
      padding: edges(SPACE, SPACE, 12.0, SPACE),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, parts))
}
