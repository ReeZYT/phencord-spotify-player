use std::sync::Arc;

use super::{
   super::{
      effects::BarStyle,
      lyrics::{
         Lyrics,
         tests::from_lrc,
      },
      parts::{
         Glyph,
         Part,
      },
      state::{
         NowPlaying,
         Repeat,
         Song,
      },
      view::{
         self,
         Looks,
      },
   },
   T,
   playing,
   song,
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

pub(super) const OPEN: Looks = Looks {
   album:       true,
   folded:      false,
   lyrics_rows: 3,
   volume_open: false,
   big:         false,
   bar:         BarStyle::Normal,
   activity:    None,
   saved:       None,
};
const FOLDED: Looks = Looks {
   album:       true,
   folded:      true,
   lyrics_rows: 3,
   volume_open: false,
   big:         false,
   bar:         BarStyle::Normal,
   activity:    None,
   saved:       None,
};

pub(super) fn part(ui: &Ui) -> Option<&Part> {
   match ui {
      Ui::SpotifyPart(part) => Some(part),
      _ => None,
   }
}

/// The element and everything in it.
pub(super) fn all(ui: &Ui) -> Vec<&Ui> {
   let mut found = vec![ui];
   if let Some(Part::Panel(panel)) = part(ui) {
      found.extend(panel.children.iter().flat_map(all));
   }
   found
}

pub(super) fn texts(ui: &Ui) -> Vec<&str> {
   all(ui)
      .into_iter()
      .filter_map(|ui| {
         match ui {
            Ui::Text { text, .. } => Some(text.as_str()),
            _ => None,
         }
      })
      .collect()
}

/// Keys of everything you can click, the parts of the bar only count once.
pub(super) fn click_keys(ui: &Ui) -> Vec<u32> {
   let mut keys: Vec<u32> = all(ui)
      .into_iter()
      .filter_map(|ui| {
         match (part(ui), ui) {
            (Some(Part::GlyphButton(button)), _) => Some(button.action.key),
            (Some(Part::Panel(panel)), _) => panel.press.map(|press| press.key).or(panel.drag.map(|drag| drag.key)),
            (_, Ui::IconButton { action, .. }) => Some(action.key),
            _ => None,
         }
      })
      .collect();
   keys.dedup();
   keys
}

/// Keys of the buttons that Discord draws. It knows them by their key, so two with
/// the same one share their colors and clicks.
pub(super) fn discords_buttons(ui: &Ui) -> Vec<u32> {
   let key_of = |ui: &Ui| {
      match (part(ui), ui) {
         (Some(Part::GlyphButton(button)), _) => Some(button.action.key),
         (_, Ui::IconButton { action, .. }) => Some(action.key),
         _ => None,
      }
   };
   all(ui).into_iter().filter_map(key_of).collect()
}

/// The icon in a box that can be clicked.
pub(super) fn glyph_of(ui: &Ui, key: u32) -> Option<Glyph> {
   let is_button = |ui: &&Ui| matches!(part(ui), Some(Part::Panel(panel)) if panel.press.is_some_and(|press| press.key == key));
   let icons = all(ui).into_iter().filter(is_button).flat_map(all);
   icons.into_iter().find_map(|ui| {
      match part(ui) {
         Some(Part::Icon { glyph, .. }) => Some(*glyph),
         _ => None,
      }
   })
}

/// Icons of the buttons in the bottom row.
pub(super) fn icons(now: &NowPlaying) -> Vec<(Glyph, UiColor)> {
   all(&view::player(now, T, OPEN))
      .into_iter()
      .filter_map(|ui| {
         match part(ui) {
            Some(Part::GlyphButton(button)) if button.glyph != Glyph::Expand => {
               Some((button.glyph, button.color))
            },
            _ => None,
         }
      })
      .collect()
}

#[test]
fn shows_the_song_and_all_buttons() {
   let now = playing(song());
   let ui = view::player(&now, T, OPEN);
   assert_eq!(texts(&ui), [
      "Late Train Home",
      "The Paper Lanterns",
      "Maps of Nowhere",
      "1:26",
      "3:42"
   ]);
   assert_eq!(click_keys(&ui), [
      view::OPEN,
      view::EXPAND,
      view::FOLD,
      view::SEEK,
      view::SHUFFLE,
      view::PREVIOUS,
      view::TOGGLE,
      view::NEXT,
      view::REPEAT,
      view::MUTE
   ]);
   assert!(texts(&view::player(&now, T + 3_400, OPEN)).contains(&"1:29"));
}

#[test]
fn shows_the_lyrics_only_when_unfolded() {
   let with = |lyrics| {
      playing(Song {
         lyrics: Some(Arc::new(lyrics)),
         ..song()
      })
   };
   let now = with(from_lrc("[01:20.00]One\n[01:28.00]Two\n[01:30.00]"));
   assert_eq!(texts(&view::player(&now, T, OPEN))[3..5], ["One", "Two"]);
   assert_eq!(texts(&view::player(&now, T + 2_000, OPEN))[3..5], [
      "Two", "1:28"
   ]);
   assert_eq!(texts(&view::player(&now, T + 4_000, OPEN))[3..5], [
      "♪", "1:30"
   ]);
   assert!(!texts(&view::player(&now, T, FOLDED)).contains(&"One"));

   // Still looking for them.
   let searching = with(Lyrics::default());
   assert_eq!(texts(&view::player(&searching, T, OPEN))[3], "♪");
}

#[test]
fn shows_as_many_lines_as_you_want() {
   let long = "I still remember the night we missed the very last train home";
   let lrc = format!("[01:20.00]One\n[01:28.00]Two\n[01:30.00]\n[01:32.00]{long}\n[01:36.00]Four");
   let now = playing(Song {
      lyrics: Some(Arc::new(from_lrc(&lrc))),
      ..song()
   });
   let lines = |lyrics_rows| {
      let ui = view::player(&now, T, Looks {
         lyrics_rows,
         ..OPEN
      });
      let texts = texts(&ui);
      texts[3..texts.len() - 2]
         .iter()
         .map(|text| (*text).to_owned())
         .collect::<Vec<_>>()
   };
   assert_eq!(lines(1), ["One"]);
   assert_eq!(lines(2), ["One", "Two"]);
   assert!(lines(3)[2].ends_with('…'));
   // The long line needs two rows.
   assert_eq!(lines(4).concat(), format!("OneTwo{long}"));
   assert_eq!(lines(10).len(), 5);
   assert_eq!(lines(10)[4], "Four");
}

#[test]
fn the_current_word_is_green() {
   let now = playing(Song {
      // Half a second for each word, the next line is too far away to matter.
      lyrics: Some(Arc::new(from_lrc("[01:26.00]aa bb cc"))),
      ..song()
   });
   let colors = |time| {
      let ui = view::player(&now, time, OPEN);
      let color_of = |ui: &&Ui| {
         match ui {
            Ui::Text { text, color, .. } if ["aa", "bb", "cc"].contains(&text.as_str()) => *color,
            _ => None,
         }
      };
      all(&ui).iter().filter_map(color_of).collect::<Vec<_>>()
   };
   let green = icons(&playing(Song {
      shuffle: Some(true),
      ..song()
   }))[0]
      .1;
   assert_eq!(colors(T), [green, UiColor::Muted, UiColor::Muted]);
   assert_eq!(colors(T + 600), [UiColor::Strong, green, UiColor::Muted]);
   assert_eq!(colors(T + 1_100), [UiColor::Strong, UiColor::Strong, green]);
}

#[test]
fn folded_shows_only_the_song_and_play() {
   let ui = view::player(&playing(song()), T, FOLDED);
   assert_eq!(texts(&ui), ["Late Train Home", "The Paper Lanterns"]);
   assert_eq!(click_keys(&ui), [view::OPEN, view::TOGGLE, view::EXPAND, view::FOLD]);
}

#[test]
fn hides_what_spotify_does_not_support() {
   let limited = Song {
      shuffle: None,
      repeat: None,
      volume: None,
      can_seek: false,
      album: String::new(),
      cover: None,
      ..song()
   };
   assert_eq!(click_keys(&view::player(&playing(limited), T, OPEN)), [
      view::OPEN,
      view::EXPAND,
      view::FOLD,
      view::PREVIOUS,
      view::TOGGLE,
      view::NEXT
   ]);

   let without_length = Song {
      duration_ms: 0,
      ..song()
   };
   let ui = view::player(&playing(without_length), T, OPEN);
   assert!(!click_keys(&ui).contains(&view::SEEK));
}

#[test]
fn hides_buttons_that_would_do_nothing() {
   let song = Song {
      can_control: false,
      can_seek: false,
      volume: None,
      ..song()
   };
   let now = playing(song);
   assert_eq!(click_keys(&view::player(&now, T, OPEN)), [
      view::OPEN,
      view::EXPAND,
      view::FOLD
   ]);
   assert_eq!(click_keys(&view::player(&now, T, FOLDED)), [
      view::OPEN,
      view::EXPAND,
      view::FOLD
   ]);
}

#[test]
fn icons_show_what_is_on() {
   let off = icons(&playing(song()));
   assert_eq!([off[0].0, off[2].0, off[4].0], [
      Glyph::Shuffle,
      Glyph::Pause,
      Glyph::Repeat
   ]);

   let on = icons(&playing(Song {
      shuffle: Some(true),
      repeat: Some(Repeat::One),
      is_playing: false,
      ..song()
   }));
   assert_eq!([on[0].0, on[2].0, on[4].0], [
      Glyph::Shuffle,
      Glyph::Play,
      Glyph::RepeatOne
   ]);

   let (gray, green) = (off[0].1, on[0].1);
   assert_ne!(gray, green);
   assert_eq!(on[4].1, green);
   assert_eq!(on[2].1, gray);
}

#[test]
fn bar_clicks_become_positions() {
   assert_eq!(view::position_of(0, 222_000), 0);
   let middle = view::position_of(view::PARTS / 2, 222_000);
   assert!((110_000..114_000).contains(&middle), "{middle}");
   assert!(view::position_of(view::PARTS - 1, 222_000) < 222_000);
}

#[test]
fn only_has_a_play_button_while_nothing_plays() {
   let idle = playing(Song {
      title: "Spotify".to_owned(),
      artist: "Nothing is playing".to_owned(),
      is_idle: true,
      can_control: true,
      ..Song::default()
   });
   let ui = view::player(&idle, T, OPEN);
   assert_eq!(texts(&ui), ["Spotify", "Nothing is playing"]);
   assert_eq!(click_keys(&ui), [view::OPEN, view::EXPAND, view::FOLD, view::TOGGLE]);
}

#[test]
fn has_a_button_for_your_devices() {
   let on_phone = playing(Song {
      can_move: true,
      is_elsewhere: true,
      device: Some("iPhone".to_owned()),
      ..song()
   });
   let ui = view::player(&on_phone, T, OPEN);
   assert_eq!(click_keys(&ui)[4..6], [view::DEVICES, view::SHUFFLE]);
   let is_monitor = |ui: &&Ui| matches!(part(ui), Some(Part::GlyphButton(button)) if button.icon == "Monitor");
   assert_eq!(all(&ui).into_iter().filter(is_monitor).count(), 0, "Discord has no such icon");
   assert_eq!(icons(&on_phone)[0], (Glyph::Devices, UiColor::Rgb(0x001E_D760)));
   assert!(!click_keys(&view::player(&on_phone, T, FOLDED)).contains(&view::DEVICES));
   assert!(!click_keys(&view::player(&playing(song()), T, OPEN)).contains(&view::DEVICES));
}

#[test]
fn has_a_button_that_hides_what_you_listen_to() {
   let eye = |activity| {
      let ui = view::player(&playing(song()), T, Looks { activity, ..OPEN });
      all(&ui).into_iter().find_map(|ui| {
         match part(ui) {
            Some(Part::GlyphButton(button)) if button.action.key == view::ACTIVITY => {
               Some((button.glyph, button.color, button.action.arg))
            },
            _ => None,
         }
      })
   };
   assert_eq!(eye(Some(true)), Some((Glyph::Eye, UiColor::Rgb(0x001E_D760), 0)));
   assert_eq!(eye(Some(false)), Some((Glyph::EyeOff, UiColor::Muted, 1)));
   assert_eq!(eye(None), None);
}
