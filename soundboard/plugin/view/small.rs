//! The small windows on top: the menus of a sound and a folder, and what they open.

use phencord_themes::{
   ElementStyle,
   FlexDir,
};

use super::{
   super::{
      board::{
         Popup,
         board,
      },
      changes::on_numpad,
      files::{
         folder_of,
         name_of,
      },
      texts::say,
   },
   CHOOSE_FOLDER,
   CHOOSE_KEYS,
   CLOSE_MENU,
   DELETE,
   EXPLORER,
   MOVE_TO,
   PLAY_SECRETLY,
   REMOVE_KEYS,
   RENAME,
   Scene,
};
use crate::plugins::{
   api::{
      Ui,
      UiAction,
      UiColor,
   },
   spotify_player::{
      kit::{
         Corner,
         Font,
         GREEN,
         RED,
         at_corner,
         boxed,
         choice,
         edges,
         icon,
         panel,
         paragraph,
         px,
         small_heading,
         small_window,
         words,
      },
      parts::Glyph,
   },
};

pub(in super::super) const SOUND_CHOICES: usize = 5;
pub(in super::super) const FOLDER_CHOICES: usize = 3;
/// Of the texts in there.
const WIDTH: f32 = 212.0;
/// More would be higher than a small window.
const MAX_FOLDERS: usize = 12;

/// The window, and something behind it that takes the clicks next to it.
pub(super) fn popup(scene: &Scene, popup: &Popup, corner: Option<Corner>) -> [Ui; 2] {
   let rows = match popup {
      Popup::Sound(_) => sound(),
      Popup::Folder(_) => folder(),
      Popup::Move(id) => folders(scene, id),
      Popup::Keys(id, problem) => keys(id, *problem),
   };
   at_corner(corner, CLOSE_MENU, small_window(rows))
}

fn entry(glyph: Glyph, text: &'static str, key: u32) -> Ui {
   let color = if key == DELETE { RED } else { UiColor::Strong };
   let icon_color = if key == DELETE { RED } else { UiColor::Muted };
   choice(icon(glyph, 16.0, icon_color), say(text), color, UiAction::new(key, 0), Vec::new())
}

fn sound() -> Vec<Ui> {
   vec![
      entry(Glyph::Headphones, "Play only for me", PLAY_SECRETLY),
      entry(Glyph::Folder, "Move to a folder", CHOOSE_FOLDER),
      entry(Glyph::Keyboard, "Choose a shortcut", CHOOSE_KEYS),
      entry(Glyph::Pencil, "Rename", RENAME),
      entry(Glyph::Trash, "Delete", DELETE),
   ]
}

fn folder() -> Vec<Ui> {
   vec![
      entry(Glyph::Pencil, "Rename", RENAME),
      entry(Glyph::Folder, "Open in the Explorer", EXPLORER),
      entry(Glyph::Trash, "Delete, keep the sounds", DELETE),
   ]
}

/// All folders, the one that the sound is in has a check mark.
fn folders(scene: &Scene, id: &str) -> Vec<Ui> {
   let current = folder_of(id);
   let row = |name: &str, is_chosen: bool, index: u64| {
      let (glyph, color) = if is_chosen { (Glyph::CheckCircle, GREEN) } else { (Glyph::Circle, UiColor::Muted) };
      choice(icon(glyph, 16.0, color), name, UiColor::Strong, UiAction::new(MOVE_TO, index), Vec::new())
   };
   let mut rows = vec![small_heading(say("Move to")), row(say("No folder"), current.is_none(), 0)];
   let folders = scene.folders.iter().zip(1..).take(MAX_FOLDERS);
   rows.extend(folders.map(|(folder, index)| row(folder, current == Some(folder), index)));
   rows
}

fn keys(id: &str, problem: Option<&'static str>) -> Vec<Ui> {
   let sound = board().sound(id);
   let current = sound.keys.or_else(|| sound.number.map(on_numpad)).map_or_else(|| say("None yet").to_owned(), |keys| keys.name());
   let (about, color) = match problem {
      Some(problem) => (say(problem), UiColor::Error),
      None => (say("Works everywhere, also while a game is in front. Esc cancels"), UiColor::Muted),
   };
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      row_gap: px(6.0),
      padding: edges(0.0, 8.0, 8.0, 8.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let text = boxed(panel(look, vec![
      words(name_of(id), Font::SMALL, WIDTH, UiColor::Muted),
      words(say("Press the keys now"), Font::HEADING, WIDTH, UiColor::Strong),
      words(&current, Font::SMALL, WIDTH, GREEN),
      paragraph(about, Font::TINY, WIDTH, color),
   ]));
   let mut rows = vec![small_heading(say("Shortcut")), text];
   if sound.keys.is_some() {
      rows.push(entry(Glyph::Trash, "Remove it", REMOVE_KEYS));
   }
   rows
}
