//! What your friends listen to, like the friend activity in Spotify.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
};

use super::super::{
   super::{
      super::{
         friends::{
            self,
            Friend,
         },
         language::{
            say,
            say_with,
         },
         parts::Glyph,
         scroll,
         together,
      },
      LISTEN_ALONG,
      OPEN_SPOTIFY,
      PLAY_HEARD,
      style::{
         boxed,
         edges,
         panel,
         px,
      },
      tokens::{
         Font,
         GREEN,
      },
   },
   Scene,
   pieces::{
      column,
      ground_of,
      icon,
      muted,
      picture,
      row,
      small_button,
      words,
   },
   scroller::{
      Row,
      scroller,
   },
   states::{
      button,
      empty,
      paragraph,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const AVATAR: f32 = 44.0;
const ROW: f32 = 76.0;
const NOTE: f32 = 150.0;
/// Everything next to the texts.
const REST: f32 = 132.0;
const MS_PER_MINUTE: u64 = 60_000;

pub(super) fn friends(scene: &Scene<'_>) -> Ui {
   let width = scene.room.side;
   let Some(friends) = friends::shown(scene.time) else {
      return empty(Glyph::Friends, "Friends", "Restart Discord once, then your friends show up here", width);
   };
   if friends.is_empty() {
      let about = "Discord friends show up here when they play something on Spotify";
      return empty(Glyph::Friends, "Nobody is listening", about, width);
   }
   let mut rows: Vec<_> = friends
      .iter()
      .map(|friend| Row::new(ROW, move |is_hovered| entry(scene, friend, is_hovered)))
      .collect();
   rows.push(Row::new(NOTE, move |_| note(width)));
   scroller(scene, scroll::SIDE, width, "phencord-player-friends", &rows)
}

fn entry(scene: &Scene<'_>, friend: &Friend, is_hovered: bool) -> Ui {
   let heard = &friend.heard;
   let is_live = heard.is_live(scene.time);
   let is_together = together::friend() == Some(friend.id);
   let width = scene.room.side - REST;
   let when = if is_live { say("now").to_owned() } else { ago(scene.time.saturating_sub(heard.last(scene.time))) };
   let color = if is_live { GREEN } else { UiColor::Muted };
   let first = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(6.0),
      ..ElementStyle::default()
   };
   let first = boxed(panel(first, vec![
      words(&friend.name, Font::BUTTON, width - 56.0, UiColor::Strong),
      words(&when, Font::TINY, 56.0, color),
   ]));
   let avatar = match scene.shelf.cover(friend.avatar.as_ref()) {
      Some(path) => picture(Some(path), AVATAR, AVATAR / 2.0),
      None => icon(Glyph::Person, AVATAR - 12.0, UiColor::Muted),
   };
   let song = if is_together { GREEN } else { UiColor::Strong };
   let mut parts = vec![
      avatar,
      column(vec![
         first,
         words(&heard.song.title, Font::SMALL, width, song),
         muted(&heard.song.artist, width),
      ]),
   ];
   if is_live && heard.song.link.is_some() {
      let color = if is_together { GREEN } else { UiColor::Muted };
      parts.push(small_button(Glyph::Headphones, color, UiAction::new(LISTEN_ALONG, friend.id)));
   }
   row(UiAction::new(PLAY_HEARD, friend.id), ground_of(is_together, is_hovered), parts)
}

fn ago(ms: u64) -> String {
   let minutes = (ms / MS_PER_MINUTE).max(1);
   if minutes < 60 { say_with("{} min", minutes) } else { say_with("{} h", minutes / 60) }
}

/// What the headphones do, and how to get a real Jam.
fn note(width: f32) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      align_items: Some(AlignVal::Start),
      row_gap: px(8.0),
      padding: edges(12.0, 8.0, 0.0, 8.0),
      ..ElementStyle::default()
   };
   let text = |text| paragraph(text, Font::TINY, width - 40.0, UiColor::Muted);
   boxed(panel(look, vec![
      text("The headphones play the same song at the same position, and go on with every new one. Needs Premium"),
      text("Only the Spotify app can start a real Jam"),
      button("Open Spotify", UiAction::new(OPEN_SPOTIFY, 0)),
   ]))
}
