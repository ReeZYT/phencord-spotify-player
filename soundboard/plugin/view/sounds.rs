//! The sounds of the opened list, or the ones that were found.

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   JustifyVal,
   LengthVal,
   OverflowVal,
};

use super::{
   super::{
      board::{
         List,
         Named,
         Sound,
         slider_position,
      },
      player,
      texts::say,
   },
   FAVORITE,
   FIRST_SLIDER,
   NAME,
   PLAY,
   SOUND_MENU,
   STOP_SOUND,
   Scene,
   VOLUME_CHOSEN,
   head,
};
use crate::plugins::{
   api::{
      Ui,
      UiAction,
      UiColor,
   },
   spotify_player::{
      kit::{
         DARK,
         Font,
         GAP,
         GREEN,
         HAIRLINE,
         MARGIN,
         RED,
         Row,
         SMALL_BUTTON,
         Typing,
         ZERO,
         any_scroller,
         boxed,
         centered,
         column,
         edges,
         empty,
         ground,
         ground_of,
         icon,
         line_around,
         pane,
         panel,
         plain_row,
         px,
         radius,
         round,
         slider,
         small_button,
         typed,
         words,
      },
      parts::{
         Glyph,
         Panel,
      },
      scroll,
      text,
   },
};

const TILE: f32 = 40.0;
const ROW: f32 = TILE + 14.0;
const NUMBER: f32 = 28.0;
const KEYS: f32 = 132.0;
const VOLUME: f32 = 130.0;
const LENGTH: f32 = 40.0;
/// Less than this for the names, then there are no shortcuts in the rows.
const MIN_NAME: f32 = 200.0;
/// Colors of the tiles, a sound always has the same one.
const COLORS: [u32; 8] = [0x7C_9CF5, 0xF5_8FA8, 0x7F_D1AE, 0xF2_B76B, 0xB9_94F2, 0x6F_C7E0, 0xE8_9B7A, 0xA9_C46C];

pub(super) fn sounds(scene: &Scene) -> Ui {
   let list = if scene.sounds.is_empty() {
      nothing(scene)
   } else {
      let rows = scene.sounds.iter().enumerate().map(|(number, (index, sound))| {
         Row::new(ROW, move |is_hovered| row(scene, number + 1, *index, sound, is_hovered && scene.popup.is_none()))
      });
      let name = format!("phencord-soundboard-{:?}-{}", scene.opened, scene.query);
      any_scroller(scroll::BOARD_SOUNDS, 0.0, &name, &rows.collect::<Vec<_>>())
   };
   let look = ElementStyle {
      flex_grow: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   let columns = (!scene.sounds.is_empty()).then(|| columns(scene));
   pane(look, [head::head(scene)].into_iter().chain(columns).chain([list]).collect())
}

fn nothing(scene: &Scene) -> Ui {
   let (glyph, title, about) = match &scene.opened {
      _ if scene.is_searching() => (Glyph::Search, "Nothing found", "Try another word"),
      List::Favorites => (Glyph::HeartLine, "No favorites", "Click a heart. The first nine get Ctrl + Alt + 1 to 9 on the number pad"),
      List::Recent => (Glyph::Clock, "Nothing played yet", "The last sounds that you play show up here"),
      _ => (Glyph::Soundboard, "No sounds yet", "Add some, MP3, WAV, OGG, FLAC and M4A work"),
   };
   empty(glyph, say(title), say(about), scene.width)
}

/// How wide the name can be, and whether there is still space for the shortcuts.
fn room_for_name(scene: &Scene) -> (f32, bool) {
   let fixed = NUMBER + TILE + VOLUME + LENGTH + 2.0 * SMALL_BUTTON + 7.0 * GAP + 2.0 * MARGIN + 16.0;
   let room = scene.width - fixed;
   let with_keys = room - KEYS - GAP;
   if with_keys >= MIN_NAME { (with_keys, true) } else { (room, false) }
}

/// What the columns below are, like in a playlist.
fn columns(scene: &Scene) -> Ui {
   let (width, has_keys) = room_for_name(scene);
   let muted = |text| words(text, Font::SMALL, width, UiColor::Muted);
   let mut parts = vec![cell(NUMBER, JustifyVal::Center, vec![muted("#")]), column(vec![muted(say("Name"))])];
   if has_keys {
      parts.push(cell(KEYS, JustifyVal::Start, vec![muted(say("Shortcut"))]));
   }
   parts.push(cell(VOLUME, JustifyVal::End, vec![icon(Glyph::Volume, 14.0, UiColor::Muted)]));
   parts.push(cell(LENGTH, JustifyVal::End, vec![icon(Glyph::Clock, 14.0, UiColor::Muted)]));
   parts.push(cell(2.0 * SMALL_BUTTON + GAP, JustifyVal::Start, Vec::new()));
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(GAP),
      height: px(28.0),
      margin: edges(0.0, MARGIN, 6.0, MARGIN),
      padding: edges(0.0, 8.0, 0.0, 8.0),
      border_widths: EdgeLengths {
         bottom: Some(LengthVal::DevicePx(1.0)),
         ..EdgeLengths::default()
      },
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      line: Some((UiColor::Muted, HAIRLINE)),
      ..panel(look, parts)
   })
}

fn row(scene: &Scene, number: usize, index: usize, sound: &Sound, is_hovered: bool) -> Ui {
   let action = |key| UiAction::new(key, index as u64);
   let count = player::count(&sound.id);
   let color = if count > 0 { GREEN } else { UiColor::Strong };
   let first = match (count, is_hovered) {
      (0, true) => icon(Glyph::Play, 14.0, UiColor::Strong),
      (0, false) => words(&number.to_string(), Font::TEXT, NUMBER, UiColor::Muted),
      // How often it plays at once.
      (2.., false) => words(&format!("{count}×"), Font::BUTTON, NUMBER, GREEN),
      _ => icon(Glyph::Stop, 14.0, GREEN),
   };
   let first = boxed(Panel {
      // The rest of the row plays it once more.
      press: (count > 0).then(|| action(STOP_SOUND)),
      ..centered(NUMBER, first)
   });
   let (width, has_keys) = room_for_name(scene);
   let name = match scene.naming(&Named::Sound(sound.id.clone())) {
      Some(typing) => name_field(typing, Font::TITLE),
      None => words(&sound.name, Font::TITLE, width, color),
   };
   let mut lines = vec![name];
   // In a folder all of them would say the same.
   let is_mixed = scene.is_searching() || !matches!(scene.opened, List::Folder(_));
   lines.extend(sound.folder.as_ref().filter(|_| is_mixed).map(|folder| words(folder, Font::SMALL, width, UiColor::Muted)));
   let mut parts = vec![first, tile(sound, TILE), column(lines)];
   if has_keys {
      parts.push(cell(KEYS, JustifyVal::Start, keys(scene, sound).into_iter().collect()));
   }
   parts.push(volume(scene, index, sound, is_hovered));
   let length = sound.seconds.map_or_else(String::new, |seconds| text::time(u64::from(seconds) * 1000));
   parts.push(cell(LENGTH, JustifyVal::End, vec![words(&length, Font::SMALL, 2.0 * LENGTH, UiColor::Muted)]));
   let (heart, heart_color) = if sound.is_favorite { (Glyph::Heart, GREEN) } else { (Glyph::HeartLine, UiColor::Muted) };
   parts.push(small_button(heart, heart_color, action(FAVORITE)));
   parts.push(small_button(Glyph::Dots, UiColor::Muted, action(SOUND_MENU)));
   let row = plain_row(ground_of(false, is_hovered), parts);
   boxed(Panel {
      press: Some(action(PLAY)),
      right_press: Some(action(SOUND_MENU)),
      tells_place: true,
      ..row
   })
}

/// Always this wide, so that all rows look the same.
fn cell(width: f32, side: JustifyVal, children: Vec<Ui>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(side),
      column_gap: px(8.0),
      width: px(width),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, children))
}

/// What the sound has instead of a cover, the first letter of its name.
pub(super) fn tile(sound: &Sound, side: f32) -> Ui {
   let sum = sound.name.bytes().fold(0_usize, |sum, byte| sum.wrapping_mul(31).wrapping_add(byte.into()));
   let letter: String = sound.name.chars().take(1).flat_map(char::to_uppercase).collect();
   let font = Font {
      size: side * 0.45,
      height: side * 0.6,
      weight: 700.0,
   };
   let mut tile = centered(side, words(&letter, font, side, DARK));
   tile.look.corner_radii = round(radius::COVER);
   tile.ground = Some((UiColor::Rgb(COLORS[sum % COLORS.len()]), 1.0));
   boxed(tile)
}

/// The shortcut in a small box. It's red if another program has it.
fn keys(scene: &Scene, sound: &Sound) -> Option<Ui> {
   let name = match (sound.keys, sound.number) {
      (Some(keys), _) => keys.name(),
      (None, Some(number)) => format!("Num {number}"),
      (None, None) => return None,
   };
   let color = if scene.taken.contains(&name) { RED } else { UiColor::Muted };
   let look = ElementStyle {
      padding: edges(2.0, 6.0, 2.0, 6.0),
      corner_radii: round(radius::COVER),
      ..ElementStyle::default()
   };
   Some(boxed(Panel {
      ground: Some((UiColor::Muted, ground::FIELD)),
      ..panel(look, vec![words(&name, Font::TINY, KEYS - 12.0, color)])
   }))
}

/// The slider is only there for the mouse. Without it only an unusual volume is shown.
fn volume(scene: &Scene, index: usize, sound: &Sound, is_hovered: bool) -> Ui {
   let has_slider = is_hovered || scene.dragged == Some(index);
   let mut parts = Vec::new();
   if has_slider {
      parts.push(slider(FIRST_SLIDER + index as u32, Some(VOLUME_CHOSEN), slider_position(sound.volume)));
   }
   if has_slider || sound.volume != 100 {
      let percent = words(&format!("{}%", sound.volume), Font::TINY, 60.0, UiColor::Muted);
      parts.push(cell(34.0, JustifyVal::End, vec![percent]));
   }
   cell(VOLUME, JustifyVal::End, parts)
}

/// A name that is a text field right now.
pub(super) fn name_field(typing: &Typing, font: Font) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      height: px(font.height),
      padding: edges(0.0, 6.0, 0.0, 6.0),
      corner_radii: round(radius::COVER),
      border_widths: line_around(),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::FIELD)),
      line: Some((UiColor::Strong, 0.9)),
      press: Some(UiAction::new(NAME, 0)),
      ..panel(look, vec![typed(typing, say("New name"), font)])
   })
}
