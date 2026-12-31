//! The row at the bottom: the sound that plays, how far it is, and how loud you hear it.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
   JustifyVal,
};

use super::{
   super::{
      board::board,
      texts::{
         say,
         say_with,
      },
   },
   LISTEN,
   OWN_VOLUME,
   SEEK,
   STOP,
   Scene,
   VOLUME_CHOSEN,
   sounds::tile,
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
         GAP,
         WHITE,
         ZERO,
         boxed,
         button,
         centered,
         column,
         edges,
         ground,
         icon,
         panel,
         px,
         radius,
         round,
         round_button,
         slider,
         words,
      },
      parts::Glyph,
      text,
   },
};

const TILE: f32 = 48.0;
/// Both sides are equally wide, that keeps the bar in the middle.
const SIDE: f32 = 264.0;
const VOLUME: f32 = 130.0;
const TIME: f32 = 40.0;

pub(super) fn bar(scene: &Scene) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(GAP),
      padding: edges(2.0, 8.0, 2.0, 8.0),
      flex_shrink: Some(0.0),
      width: FULL,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      side(JustifyVal::Start, what_plays(scene)),
      middle(scene),
      side(JustifyVal::End, own_volume(scene)),
   ]))
}

fn side(justify: JustifyVal, children: Vec<Ui>) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(justify),
      column_gap: px(GAP),
      width: px(SIDE),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, children))
}

fn what_plays(scene: &Scene) -> Vec<Ui> {
   let width = SIDE - TILE - GAP;
   let Some(now) = &scene.now else {
      let mut nothing = centered(TILE, icon(Glyph::Soundboard, 20.0, UiColor::Muted));
      nothing.look.corner_radii = round(radius::COVER);
      nothing.ground = Some((UiColor::Muted, ground::FIELD));
      return vec![boxed(nothing), column(vec![words(say("Nothing plays"), Font::BUTTON, width, UiColor::Muted)])];
   };
   let sound = board().sound(&now.id);
   let about = match (now.is_secret, now.others, &sound.folder) {
      (true, ..) => say("Only for you").to_owned(),
      (false, 0, folder) => folder.clone().unwrap_or_default(),
      (false, others, _) => say_with("And {} more", &others.to_string()),
   };
   let mut lines = vec![words(&sound.name, Font::BUTTON, width, UiColor::Strong)];
   if !about.is_empty() {
      lines.push(words(&about, Font::TINY, width, UiColor::Muted));
   }
   vec![tile(&sound, TILE), column(lines)]
}

fn middle(scene: &Scene) -> Ui {
   let now = scene.now.as_ref();
   let color = if now.is_some() { WHITE } else { UiColor::Muted };
   let stop = round_button(Glyph::Stop, 34.0, color, UiAction::new(STOP, 0));
   let label = |ms, side| {
      let look = ElementStyle {
         justify_content: Some(side),
         width: px(TIME),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      boxed(panel(look, vec![words(&text::time(ms), Font::TINY, 2.0 * TIME, UiColor::Muted)]))
   };
   let times = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(8.0),
      width: FULL,
      ..ElementStyle::default()
   };
   let times = panel(times, vec![
      label(now.map_or(0, |now| now.ms), JustifyVal::End),
      slider(SEEK, None, now.map_or(0.0, |now| now.progress)),
      label(now.map_or(0, |now| now.length_ms), JustifyVal::Start),
   ]);
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      align_items: Some(AlignVal::Center),
      row_gap: px(4.0),
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      width: ZERO,
      min_width: ZERO,
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![stop, boxed(times)]))
}

/// Others don't notice this one.
fn own_volume(scene: &Scene) -> Vec<Ui> {
   let tooltip = if scene.listens { "You hear the sounds too" } else { "You don't hear the sounds" };
   let volume = if scene.listens { f32::from(scene.own_volume) / 100.0 } else { 0.0 };
   let look = ElementStyle {
      width: px(VOLUME),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   vec![
      button(LISTEN, 0, Glyph::Headphones, say(tooltip), scene.listens, 32.0),
      boxed(panel(look, vec![slider(OWN_VOLUME, Some(VOLUME_CHOSEN), volume)])),
   ]
}
