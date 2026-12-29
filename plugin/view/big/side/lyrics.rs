//! All lines of the lyrics. The current one stays in the middle, and a click on
//! any of them jumps there.

use phencord_themes::{
   ElementStyle,
   FlexDir,
   JustifyVal,
};

use super::super::{
   super::{
      super::{
         lyrics::Word,
         parts::{
            Glyph,
            Panel,
         },
         scroll,
         state::NowPlaying,
         text,
      },
      LINE,
      style::{
         FULL,
         boxed,
         edges,
         line,
         panel,
         round,
      },
      tokens::{
         radius,
      },
   },
   Scene,
   pieces::ground_of,
   scroller::{
      Row,
      scroller_at,
   },
   states::empty,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const FONT: f32 = 18.0;
const LINE_HEIGHT: f32 = 25.0;
const BETWEEN: f32 = 12.0;
const MAX_ROWS: usize = 4;

pub(super) fn lyrics(scene: &Scene<'_>, now: &NowPlaying) -> Ui {
   let width = scene.room.side;
   let song = now.song();
   let Some(lyrics) = &song.lyrics else {
      let about = "Nobody has added them for this song, or they are turned off in the settings";
      return empty(Glyph::Lyrics, "No lyrics", about, width);
   };
   let position = now.position(scene.time);
   let lines: Vec<_> = lyrics.lines().collect();
   if lines.is_empty() {
      return empty(Glyph::Lyrics, "No lyrics yet", "Still looking for them", width);
   }
   let current = lines.partition_point(|&(at, _)| at <= position).checked_sub(1);
   let can_jump = song.can_seek;
   let rows: Vec<_> = lines
      .into_iter()
      .enumerate()
      .map(|(index, (at, words))| {
         let rows = wrap(words, width - 40.0);
         let height = rows.len() as f32 * LINE_HEIGHT + BETWEEN;
         let color = match current {
            Some(current) if index == current => UiColor::Strong,
            _ => UiColor::Muted,
         };
         Row::new(height, move |is_hovered| {
            sung(&rows, color, can_jump.then(|| UiAction::new(LINE, at)), is_hovered)
         })
      })
      .collect();
   let name = format!("phencord-player-lyrics-{}-{}", song.title, song.artist);
   scroller_at(scene, scroll::SIDE, width, &name, &rows, Some(current.unwrap_or(0)))
}

fn wrap(words: &[Word], width: f32) -> Vec<String> {
   let words = words.iter().map(|word| word.text.as_str());
   text::wrap(words, FONT, width, MAX_ROWS).iter().map(|row| row.concat()).collect()
}

fn sung(rows: &[String], color: UiColor, press: Option<UiAction>, is_hovered: bool) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      justify_content: Some(JustifyVal::Center),
      width: FULL,
      height: FULL,
      padding: edges(0.0, 8.0, 0.0, 8.0),
      corner_radii: round(radius::ROW),
      ..ElementStyle::default()
   };
   let rows = rows.iter().map(|row| line(row.clone(), FONT, LINE_HEIGHT, 700.0, color));
   boxed(Panel {
      ground: press.and_then(|_| ground_of(false, is_hovered)),
      press,
      ..panel(look, rows.collect())
   })
}
