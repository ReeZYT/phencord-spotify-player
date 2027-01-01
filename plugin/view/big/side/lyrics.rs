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

const MAX_ROWS: usize = 4;

/// How large the lines are, and where.
#[derive(Clone, Copy)]
struct Size {
   font:    f32,
   line:    f32,
   between: f32,
   /// Next to the text.
   space:   f32,
   /// One of the constants in `scroll`.
   area:    usize,
}

const NORMAL: Size = Size {
   font:    18.0,
   line:    25.0,
   between: 12.0,
   space:   8.0,
   area:    scroll::SIDE,
};
const LARGE: Size = Size {
   font:    32.0,
   line:    42.0,
   between: 20.0,
   space:   32.0,
   area:    scroll::SONGS,
};

pub(super) fn lyrics(scene: &Scene<'_>, now: &NowPlaying) -> Ui {
   lines(scene, now, NORMAL, scene.room.side)
}

/// In the middle instead of the songs.
pub(super) fn big(scene: &Scene<'_>, now: &NowPlaying) -> Ui {
   lines(scene, now, LARGE, scene.room.songs)
}

fn lines(scene: &Scene<'_>, now: &NowPlaying, size: Size, width: f32) -> Ui {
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
         let rows = wrap(words, size.font, width - 24.0 - 2.0 * size.space);
         let height = rows.len() as f32 * size.line + size.between;
         let color = match current {
            Some(current) if index == current => UiColor::Strong,
            _ => UiColor::Muted,
         };
         Row::new(height, move |is_hovered| {
            sung(&rows, size, color, can_jump.then(|| UiAction::new(LINE, at)), is_hovered)
         })
      })
      .collect();
   let name = format!("phencord-player-lyrics-{}-{}", song.title, song.artist);
   // The width of the middle depends on the window.
   let fixed = if size.area == scroll::SIDE { width } else { 0.0 };
   scroller_at(scene, size.area, fixed, &name, &rows, Some(current.unwrap_or(0)))
}

fn wrap(words: &[Word], font: f32, width: f32) -> Vec<String> {
   let words = words.iter().map(|word| word.text.as_str());
   text::wrap(words, font, width, MAX_ROWS).iter().map(|row| row.concat()).collect()
}

fn sung(rows: &[String], size: Size, color: UiColor, press: Option<UiAction>, is_hovered: bool) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      justify_content: Some(JustifyVal::Center),
      width: FULL,
      height: FULL,
      padding: edges(0.0, size.space, 0.0, size.space),
      corner_radii: round(radius::ROW),
      ..ElementStyle::default()
   };
   let rows = rows.iter().map(|row| line(row.clone(), size.font, size.line, 700.0, color));
   boxed(Panel {
      ground: press.and_then(|_| ground_of(false, is_hovered)),
      press,
      ..panel(look, rows.collect())
   })
}
