//! Cover, name and the buttons of the opened list.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   OverflowVal,
};

use super::{
   super::{
      super::{
         language::{
            say,
            say_with,
         },
         library::{
            Field,
            Kind,
            List,
         },
         parts::{
            Glyph,
            Panel,
         },
         text,
      },
      KEEP,
      LIST_MENU,
      NAME,
      PLAY_ALL,
      style::{
         FULL,
         boxed,
         edges,
         panel,
         px,
         round,
      },
      tokens::{
         Font,
         GREEN,
         SPACE,
         ground,
         radius,
      },
   },
   Scene,
   pieces::{
      SMALL_BUTTON,
      column,
      line_around,
      list_cover,
      round_button,
      small_button,
      words,
   },
   search::{
      typed,
      typing_in,
   },
   states::button,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const COVER: f32 = 96.0;
const PLAY: f32 = 48.0;
/// The most that the button for saving it needs.
const KEEP_WIDTH: f32 = 110.0;
/// Between the new name and the line around it.
const INSET: f32 = 8.0;

pub(super) fn head(scene: &Scene<'_>, list: &List, can_play: bool) -> Ui {
   let kind = match list.kind {
      Kind::Album => "Album",
      Kind::Artist => "Artist",
      Kind::Show => "Podcast",
      Kind::Radio => "Radio",
      Kind::Liked | Kind::Playlist => "Playlist",
   };
   let keep = scene.shelf.is_kept(list).map(|is_kept| keep_button(list.kind, is_kept));
   let has_menu = scene.shelf.can_manage(list);
   let keep_width = match keep {
      Some(_) => KEEP_WIDTH,
      None if has_menu => SMALL_BUTTON + SPACE,
      None => 0.0,
   };
   let width = scene.room.name(COVER + PLAY + keep_width);
   let lines = vec![
      words(kind, Font::SMALL, width, UiColor::Strong),
      title(scene, list, width),
      words(&about(list), Font::SMALL, width, UiColor::Muted),
   ];
   let mut parts = vec![list_cover(scene.shelf, list, COVER), column(lines)];
   parts.extend(keep);
   if has_menu {
      parts.push(small_button(Glyph::Dots, UiColor::Muted, UiAction::new(LIST_MENU, 0)));
   }
   if can_play {
      // While it plays the button pauses it.
      let glyph = if scene.is_playing(list) { Glyph::Pause } else { Glyph::Play };
      parts.push(round_button(glyph, PLAY, GREEN, UiAction::new(PLAY_ALL, 0)));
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

/// A click on the name of your own playlists turns it into a text field.
fn title(scene: &Scene<'_>, list: &List, width: f32) -> Ui {
   // Podcasts often have long names.
   let font = if text::fit(list.title(), Font::HUGE.size, width) == list.title() { Font::HUGE } else { Font::LARGE };
   let press = scene.shelf.can_manage(list).then(|| UiAction::new(NAME, 0));
   let Some(name) = scene.shelf.new_name(list) else {
      let name = words(list.title(), font, width, UiColor::Strong);
      // Only the name can be clicked, not the space next to it.
      let look = ElementStyle {
         align_self: Some(AlignVal::Start),
         ..ElementStyle::default()
      };
      return boxed(Panel {
         press,
         ..panel(look, vec![name])
      });
   };
   let typing = typing_in(scene, Field::Name, name);
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      height: px(font.height),
      // The name stays where it was, the line is one pixel wide.
      margin: edges(0.0, 0.0, 0.0, -INSET),
      padding: edges(0.0, INSET, 0.0, INSET - 1.0),
      corner_radii: round(radius::ROW),
      border_widths: line_around(),
      overflow_x: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::FIELD)),
      line: Some((UiColor::Strong, 0.9)),
      press,
      ..panel(look, vec![typed(&typing, "Name of the playlist", font)])
   })
}

/// Albums are saved with a heart, everything else is followed.
fn keep_button(kind: Kind, is_kept: bool) -> Ui {
   let press = UiAction::new(KEEP, 0);
   match (kind, is_kept) {
      (Kind::Album, true) => small_button(Glyph::Heart, GREEN, press),
      (Kind::Album, false) => small_button(Glyph::HeartLine, UiColor::Muted, press),
      (_, true) => button("Following", press),
      (_, false) => button("Follow", press),
   }
}

/// Whose it is and how many songs are in it.
fn about(list: &List) -> String {
   let by = Some(list.by.clone()).filter(|by| !by.is_empty());
   let count = |count| if list.kind == Kind::Show { say_with("{} episodes", count) } else { songs(count) };
   let parts: Vec<_> = by.into_iter().chain(list.count.map(count)).collect();
   parts.join(" · ")
}

pub(super) fn songs(count: u64) -> String {
   if count == 1 { say("1 song").to_owned() } else { say_with("{} songs", count) }
}
