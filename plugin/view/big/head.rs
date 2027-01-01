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
            ListChoice,
            Load,
         },
         parts::{
            Glyph,
            Panel,
         },
         text,
      },
      HEAD_ARTIST,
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
      artists,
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
   let shelf = scene.shelf;
   let keep = shelf.is_kept(list).map(|is_kept| keep_button(list.kind, is_kept));
   let has_menu = ListChoice::ALL.into_iter().any(|choice| shelf.has_list_choice(list, choice));
   let keep_width = match keep {
      Some(_) if matches!(list.kind, Kind::Album | Kind::Playlist) => SMALL_BUTTON + SPACE,
      Some(_) => KEEP_WIDTH,
      None => 0.0,
   };
   let menu_width = if has_menu { SMALL_BUTTON + SPACE } else { 0.0 };
   let width = scene.room.name(COVER + PLAY + keep_width + menu_width);
   let kind = match list.is_public {
      Some(true) if list.kind == Kind::Playlist => say("Public playlist"),
      Some(false) if shelf.can_manage(list) => say("Private playlist"),
      _ => kind,
   };
   let mut lines = vec![words(kind, Font::SMALL, width, UiColor::Strong), title(scene, list, width)];
   if list.kind == Kind::Playlist && !list.about.is_empty() {
      lines.push(words(&list.about, Font::SMALL, width, UiColor::Muted));
   }
   lines.push(about(scene, list, width));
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

/// Albums and playlists are saved with a heart, everything else is followed.
fn keep_button(kind: Kind, is_kept: bool) -> Ui {
   let press = UiAction::new(KEEP, 0);
   match (kind, is_kept) {
      (Kind::Album | Kind::Playlist, true) => small_button(Glyph::Heart, GREEN, press),
      (Kind::Album | Kind::Playlist, false) => small_button(Glyph::HeartLine, UiColor::Muted, press),
      (_, true) => button("Following", press),
      (_, false) => button("Follow", press),
   }
}

/// Whose it is, how many songs are in it, and how long that takes.
fn about(scene: &Scene<'_>, list: &List, width: f32) -> Ui {
   let count = |count| if list.kind == Kind::Show { say_with("{} episodes", count) } else { songs(count) };
   let year = Some(list.about.clone()).filter(|year| list.kind == Kind::Album && !year.is_empty());
   let parts = [year, list.count.map(count), length(scene, list)];
   let facts = parts.into_iter().flatten().collect::<Vec<_>>().join(" · ");
   let by = list.by.as_str();
   if by.is_empty() {
      return words(&facts, Font::SMALL, width, UiColor::Muted);
   }
   if list.kind != Kind::Album || scene.shelf.tracks().is_empty() {
      let all = if facts.is_empty() { by.to_owned() } else { format!("{by} · {facts}") };
      return words(&all, Font::SMALL, width, UiColor::Muted);
   }
   let for_facts = text::width(&facts, Font::SMALL.size) + 20.0;
   let look = ElementStyle {
      column_gap: px(4.0),
      ..ElementStyle::default()
   };
   let press = |artist| UiAction::new(HEAD_ARTIST, artist);
   boxed(panel(look, vec![
      artists(by, Font::SMALL, (width - for_facts).max(60.0), UiColor::Strong, press),
      words(&format!("· {facts}"), Font::SMALL, for_facts, UiColor::Muted),
   ]))
}

/// Of all songs together. As long as some of them aren't loaded it's only a guess.
fn length(scene: &Scene<'_>, list: &List) -> Option<String> {
   if !matches!(list.kind, Kind::Liked | Kind::Playlist | Kind::Album | Kind::Radio) {
      return None;
   }
   let (_, Load::Ready(tracks)) = scene.shelf.opened.as_ref()? else {
      return None;
   };
   let loaded = tracks.items.len() as u64;
   let ms: u64 = tracks.items.iter().map(|track| track.duration_ms).sum();
   if ms == 0 {
      return None;
   }
   let all = tracks.total.or(list.count).unwrap_or(loaded).max(loaded);
   let is_guess = tracks.next.is_some();
   let minutes = (if is_guess { ms / loaded * all } else { ms }).div_ceil(60_000);
   let text = match (minutes / 60, minutes % 60) {
      (0, minutes) => say_with("{} min", minutes),
      (hours, _) if is_guess => say_with("{} hr", hours),
      (hours, minutes) => format!("{} {}", say_with("{} hr", hours), say_with("{} min", minutes)),
   };
   Some(if is_guess { say_with("about {}", text) } else { text })
}

pub(super) fn songs(count: u64) -> String {
   if count == 1 { say("1 song").to_owned() } else { say_with("{} songs", count) }
}
