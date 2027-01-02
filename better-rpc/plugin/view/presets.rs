//! Your presets and the games on the left.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
};

use super::{
   super::{
      activity::{
         Activity,
         Input,
      },
      desk::{
         Desk,
         Own,
         Source,
      },
      games::GAMES,
      texts::say,
   },
   NEW,
   OPEN_GAME,
   OPEN_OWN,
   fields::input,
   picture,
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
         GREEN,
         Row,
         any_scroller,
         boxed,
         column,
         edges,
         ground_of,
         pane,
         panel,
         plain_row,
         px,
         radius,
         rest,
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

const PICTURE: f32 = 36.0;
const ROW: f32 = PICTURE + 12.0;
const HEADING: f32 = 34.0;

pub(super) fn presets(desk: &Desk, width: f32) -> Ui {
   let (own, games) = desk.found();
   let heading = |text: &'static str| Row::new(HEADING, move |_| heading(say(text), width));
   let mut rows = Vec::new();
   if !own.is_empty() {
      rows.push(heading("Your presets"));
      rows.extend(own.iter().map(|own| Row::new(ROW, move |is_hovered| own_row(desk, own, is_hovered, width))));
   }
   if !games.is_empty() {
      rows.push(heading("Games"));
      rows.extend(games.iter().map(|index| Row::new(ROW, move |is_hovered| game_row(desk, *index, is_hovered, width))));
   }
   if rows.is_empty() {
      rows.push(heading("Nothing found"));
   }
   let look = ElementStyle {
      width: px(width),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let search = ElementStyle {
      padding: edges(0.0, 10.0, 6.0, 10.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   pane(look, vec![
      title(width),
      boxed(panel(search, vec![input(desk, Input::Search, "Search", width - 20.0)])),
      any_scroller(scroll::RPC_PRESETS, width, "phencord-rpc-presets", &rows),
   ])
}

fn title(width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      padding: edges(8.0, 8.0, 4.0, 16.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let plus = small_button(Glyph::Plus, UiColor::Muted, UiAction::new(NEW, 0));
   boxed(panel(look, vec![
      words(say("Presets"), Font::HEADING, width - 70.0, UiColor::Strong),
      rest(Some(plus), JustifyVal::End),
   ]))
}

fn heading(text: &str, width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::End),
      height: px(HEADING),
      padding: edges(0.0, 8.0, 6.0, 8.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![words(text, Font::TINY, width - 40.0, UiColor::Muted)]))
}

fn own_row(desk: &Desk, own: &Own, is_hovered: bool, width: f32) -> Ui {
   let Activity { large, small, .. } = &own.activity;
   let url = if large.trim().is_empty() { small } else { large };
   let action = UiAction::new(OPEN_OWN, own.id);
   row(desk, Source::Own(own.id), own.activity.shown_title(), url, action, is_hovered, width)
}

fn game_row(desk: &Desk, index: usize, is_hovered: bool, width: f32) -> Ui {
   let game = &GAMES[index];
   row(desk, Source::Game(index), game.title, &game.picture(), UiAction::new(OPEN_GAME, index as u64), is_hovered, width)
}

fn row(desk: &Desk, source: Source, title: &str, url: &str, press: UiAction, is_hovered: bool, width: f32) -> Ui {
   let is_opened = desk.opened == source;
   let is_live = desk.live.as_ref().is_some_and(|live| live.source == source);
   let is_game = matches!(source, Source::Game(_));
   let is_edited = if is_opened { desk.is_changed() } else { desk.edited.iter().any(|(other, _)| *other == source) };
   let width = width - PICTURE - 48.0;
   let mut lines = vec![words(title, Font::BUTTON, width, UiColor::Strong)];
   if is_live {
      lines.push(words(say("Live"), Font::TINY, width, GREEN));
   } else if is_edited && !is_game {
      lines.push(words(say("Changed, not saved"), Font::TINY, width, UiColor::Muted));
   }
   boxed(Panel {
      press: Some(press),
      ..plain_row(ground_of(is_opened, is_hovered), vec![picture(url, true, PICTURE, radius::ROW), column(lines)])
   })
}
