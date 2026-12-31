//! All sounds, the favorites and your folders on the left.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
};

use super::{
   super::{
      board::{
         List,
         Named,
      },
      texts::{
         say,
         say_with,
      },
   },
   FOLDER_MENU,
   LISTS,
   NEW_FOLDER,
   OPEN_LIST,
   Scene,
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
         Font,
         PURPLE,
         Row,
         WHITE,
         any_scroller,
         boxed,
         centered,
         column,
         edges,
         ground,
         ground_of,
         icon,
         pane,
         panel,
         paragraph,
         plain_row,
         px,
         radius,
         rest,
         round,
         small_button,
         words,
      },
      parts::{
         Glyph,
         Panel,
      },
      scroll,
   },
};

const COVER: f32 = 44.0;
const ROW: f32 = COVER + 12.0;
/// Everything next to the name: cover, menu and space.
const REST: f32 = 116.0;

pub(super) fn lists(scene: &Scene) -> Ui {
   let rows = scene.lists.iter().zip(0..).map(|((list, count), index)| {
      Row::new(ROW, move |is_hovered| row(scene, list, *count, index, is_hovered && scene.popup.is_none()))
   });
   let look = ElementStyle {
      width: px(LISTS),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   pane(look, vec![
      title(),
      any_scroller(scroll::BOARD_LISTS, LISTS, "phencord-soundboard-lists", &rows.collect::<Vec<_>>()),
      note(),
   ])
}

fn title() -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      padding: edges(10.0, 12.0, 6.0, 16.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let plus = small_button(Glyph::Plus, UiColor::Muted, UiAction::new(NEW_FOLDER, 0));
   boxed(panel(look, vec![
      words(say("Your sounds"), Font::HEADING, LISTS - 70.0, UiColor::Strong),
      rest(Some(plus), JustifyVal::End),
   ]))
}

fn row(scene: &Scene, list: &List, count: usize, index: u64, is_hovered: bool) -> Ui {
   let is_opened = scene.opened == *list && !scene.is_searching();
   let is_folder = matches!(list, List::Folder(_));
   let menu = is_folder.then(|| UiAction::new(FOLDER_MENU, index));
   let width = LISTS - REST;
   let naming = if let List::Folder(folder) = list { scene.naming(&Named::Folder(folder.clone())) } else { None };
   // The title in the middle is a text field then, one of them is enough.
   let name = match naming.filter(|_| !is_opened) {
      Some(typing) => name_field(typing, Font::TITLE),
      None => words(&name_of(list), Font::TITLE, width, UiColor::Strong),
   };
   let lines = vec![name, words(&amount(count), Font::SMALL, width, UiColor::Muted)];
   let mut parts = vec![cover(list, None, COVER), column(lines)];
   parts.extend(menu.filter(|_| is_hovered).map(|menu| small_button(Glyph::Dots, UiColor::Muted, menu)));
   boxed(Panel {
      press: Some(UiAction::new(OPEN_LIST, index)),
      right_press: menu,
      tells_place: menu.is_some(),
      ..plain_row(ground_of(is_opened, is_hovered), parts)
   })
}

pub(super) fn name_of(list: &List) -> String {
   match list {
      List::All => say("All sounds").to_owned(),
      List::Favorites => say("Favorites").to_owned(),
      List::Recent => say("Recently played").to_owned(),
      List::Folder(folder) => folder.clone(),
   }
}

pub(super) fn amount(count: usize) -> String {
   if count == 1 { say("1 sound").to_owned() } else { say_with("{} sounds", &count.to_string()) }
}

/// The favorites look like the liked songs. `other` is shown instead of the list.
pub(super) fn cover(list: &List, other: Option<Glyph>, side: f32) -> Ui {
   let gray = (UiColor::Muted, ground::EMPTY);
   let (glyph, color, ground) = match (other, list) {
      (Some(glyph), _) => (glyph, UiColor::Strong, gray),
      (None, List::Favorites) => (Glyph::Heart, WHITE, (PURPLE, 1.0)),
      (None, List::All) => (Glyph::Soundboard, UiColor::Strong, gray),
      (None, List::Recent) => (Glyph::Clock, UiColor::Strong, gray),
      (None, List::Folder(_)) => (Glyph::Folder, UiColor::Strong, gray),
   };
   let mut cover = centered(side, icon(glyph, side * 0.45, color));
   cover.look.corner_radii = round(radius::COVER);
   cover.ground = Some(ground);
   boxed(cover)
}

/// Others can't turn this soundboard off, so it's up to you.
fn note() -> Ui {
   let look = ElementStyle {
      padding: edges(10.0, 16.0, 12.0, 16.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let text = "Please don't abuse it. Others can't mute this soundboard, only you as a whole. There is no limit for the volume";
   boxed(panel(look, vec![paragraph(say(text), Font::TINY, LISTS - 32.0, UiColor::Muted)]))
}
