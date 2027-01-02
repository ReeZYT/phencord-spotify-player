//! Your profile, and everything about the player that can be changed in it.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
   JustifyVal,
};

use super::{
   super::{
      super::{
         account::Status,
         activity,
         effects::BarStyle,
         language::{
            Language,
            say,
         },
         library::{
            Kind,
            Load,
         },
         parts::Glyph,
         preferences::{
            self,
            Loudness,
         },
         scroll,
      },
      ACTIVITY,
      EXCLUSIVE,
      LANGUAGE,
      LOUDNESS,
      OPEN_PROFILE,
      BAR_STYLE,
      SIGN_OUT,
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
         SPACE,
         ground,
      },
   },
   Scene,
   chips::choices,
   head,
   pieces::{
      centered,
      column,
      heading,
      icon,
      rest,
      sized_picture,
      words,
   },
   scroller::{
      Row,
      scroller,
   },
   shortcuts,
   side::info::quality,
   states::{
      button,
      paragraph,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const PICTURE: f32 = 96.0;
const HEAD: f32 = PICTURE + 2.0 * SPACE;
const HEADING: f32 = 48.0;
const SETTING: f32 = 64.0;
const NOTE: f32 = 44.0;
/// For the buttons of a setting, they are on the right.
const BUTTONS: f32 = 290.0;

const fn name(loudness: Loudness) -> &'static str {
   match loudness {
      Loudness::Off => "Off",
      Loudness::Quiet => "Quiet",
      Loudness::Normal => "Normal",
      Loudness::Loud => "Loud",
   }
}

const fn name_of_bar(bar: BarStyle) -> &'static str {
   match bar {
      BarStyle::Normal => "Normal",
      BarStyle::Wave => "Wave",
      BarStyle::Pulse => "Pulse",
      BarStyle::Spectrum => "Spectrum",
   }
}

pub(super) fn profile(scene: &Scene<'_>) -> Ui {
   let width = scene.room.songs;
   let preferences = preferences::current();
   let sound = preferences.sound;
   let title = |text| Row::new(HEADING, move |_| heading(text, width - 16.0));
   let loudness = Loudness::ALL.iter().position(|one| Some(*one) == sound.loudness);
   let language = Language::ALL.iter().position(|one| Some(*one) == preferences.language);
   let bar = BarStyle::ALL.iter().position(|one| *one == preferences.bar);
   let mut rows = vec![
      Row::new(HEAD, |_| who(scene)),
      title("Look"),
      Row::new(SETTING + 16.0, move |_| {
         let buttons = choices(&BarStyle::ALL.map(name_of_bar), bar, BAR_STYLE);
         let about = "Pulse and Spectrum move with the music that plays on this PC";
         setting("Bar of the song", about, buttons, width)
      }),
      title("Sound"),
      Row::new(SETTING, move |_| {
         let song = scene.now.map(|now| now.song()).filter(|song| !song.is_idle);
         let quality = words(&quality(song), Font::TEXT, BUTTONS, UiColor::Strong);
         setting("Quality", "Spotify picks it, other apps can't change it", quality, width)
      }),
      Row::new(SETTING, move |_| {
         let buttons = choices(&Loudness::ALL.map(name), loudness, LOUDNESS);
         setting("Loudness", "Makes all songs equally loud", buttons, width)
      }),
      Row::new(SETTING + 16.0, move |_| {
         let buttons = choices(&["Off", "On"], Some(usize::from(sound.is_exclusive)), EXCLUSIVE);
         let about = "Sends the sound to your device unchanged. You can't hear anything else meanwhile";
         setting("Exclusive mode", about, buttons, width)
      }),
      Row::new(NOTE, move |_| {
         let is_off = scene.now.is_none_or(|now| now.song().device.as_deref() != Some("Discord on this PC"));
         let text = if is_off {
            "These need \"Play without the Spotify app\" in the settings"
         } else {
            "The music stops for a moment when you change this"
         };
         let look = ElementStyle {
            padding: edges(4.0, 8.0, 0.0, 8.0),
            ..ElementStyle::default()
         };
         boxed(panel(look, vec![paragraph(text, Font::TINY, width - 48.0, UiColor::Muted)]))
      }),
      title("Shortcuts"),
   ];
   if let Some(is_shown) = activity::is_shown() {
      // Above the sound.
      rows.insert(3, Row::new(SETTING + 16.0, move |_| {
         let buttons = choices(&["Off", "On"], Some(usize::from(is_shown)), ACTIVITY);
         let about = "Others see it in your Discord status, no matter which device plays it";
         setting("Show what you listen to", about, buttons, width)
      }));
   }
   rows.extend(shortcuts::rows(preferences.shortcuts, width));
   rows.push(title("Shortcuts in this window"));
   rows.extend(shortcuts::fixed(width));
   rows.extend([
      title("Language"),
      Row::new(SETTING, move |_| {
         let names = [&["Automatic"][..], &Language::ALL.map(Language::name)].concat();
         let chosen = language.map_or(0, |language| language + 1);
         let look = ElementStyle {
            padding: edges(0.0, 8.0, 0.0, 8.0),
            ..ElementStyle::default()
         };
         boxed(panel(look, vec![choices(&names, Some(chosen), LANGUAGE)]))
      }),
   ]);
   if scene.shelf.profile.is_some() {
      rows.push(title("Account"));
      rows.push(Row::new(SETTING, |_| account(scene.shelf.account)));
   }
   scroller(scene, scroll::SONGS, 0.0, "phencord-player-profile", &rows)
}

/// Picture, name, and what is in your library.
fn who(scene: &Scene<'_>) -> Ui {
   let shelf = scene.shelf;
   let profile = shelf.profile.as_ref();
   let picture = profile.and_then(|profile| profile.picture.as_ref());
   let picture = if picture.is_some() {
      sized_picture(shelf, picture, PICTURE, PICTURE / 2.0)
   } else {
      let mut person = centered(PICTURE, icon(Glyph::Person, 44.0, UiColor::Muted));
      person.look.corner_radii = round(PICTURE / 2.0);
      person.ground = Some((UiColor::Muted, ground::EMPTY));
      boxed(person)
   };
   let name = profile.map_or_else(|| say("Your Spotify account"), |profile| &profile.name);
   let width = scene.room.name(PICTURE);
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(SPACE),
      width: FULL,
      height: FULL,
      padding: edges(0.0, 8.0, 0.0, 8.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![
      picture,
      column(vec![
         words(say("Profile"), Font::SMALL, width, UiColor::Strong),
         words(name, Font::HUGE, width, UiColor::Strong),
         words(&library(scene), Font::SMALL, width, UiColor::Muted),
      ]),
   ]))
}

fn library(scene: &Scene<'_>) -> String {
   let Load::Ready(lists) = &scene.shelf.lists else {
      return String::new();
   };
   let playlists = lists.iter().filter(|list| list.kind == Kind::Playlist).count();
   let liked = lists.iter().find(|list| list.kind == Kind::Liked);
   let liked = liked.and_then(|list| Some(format!("{}: {}", list.title(), head::songs(list.count?))));
   let playlists = if playlists == 1 { "1 Playlist".to_owned() } else { format!("{playlists} Playlists") };
   [Some(playlists), liked].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// Name and explanation on the left, and something to change it on the right.
pub(super) fn setting(name: &str, about: &str, control: Ui, width: f32) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(SPACE),
      width: FULL,
      height: FULL,
      padding: edges(0.0, 8.0, 0.0, 8.0),
      ..ElementStyle::default()
   };
   let texts = (width - BUTTONS - 4.0 * SPACE).max(80.0);
   let lines = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      width: px(texts),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let mut texts_of = vec![words(say(name), Font::TITLE, texts, UiColor::Strong)];
   if !about.is_empty() {
      texts_of.push(paragraph(about, Font::TINY, texts, UiColor::Muted));
   }
   boxed(panel(look, vec![
      boxed(panel(lines, texts_of)),
      rest(Some(control), JustifyVal::End),
   ]))
}

fn account(status: Status) -> Ui {
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(8.0),
      height: FULL,
      padding: edges(0.0, 8.0, 0.0, 8.0),
      ..ElementStyle::default()
   };
   let mut buttons = vec![button("Open your profile in Spotify", UiAction::new(OPEN_PROFILE, 0))];
   if matches!(status, Status::SignedIn | Status::Outdated) {
      buttons.push(button("Sign out", UiAction::new(SIGN_OUT, 0)));
   }
   boxed(panel(look, buttons))
}
