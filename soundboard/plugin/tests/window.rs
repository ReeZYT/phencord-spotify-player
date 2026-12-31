//! What the window shows, and the keys.

use super::{
   super::{
      board::{
         Popup,
         board,
      },
      changes::{
         self,
         on_numpad,
      },
      keys,
      status::{
         self,
         Status,
      },
      texts::{
         german,
         set_german,
      },
      view,
      window,
   },
   Folder,
   click,
};
use crate::plugins::{
   api::Ui,
   spotify_player::{
      parts::Part,
      shortcuts::{
         CTRL,
         Keys,
      },
   },
};

fn texts(ui: &Ui) -> Vec<String> {
   match ui {
      Ui::Text { text, .. } => vec![text.clone()],
      Ui::SpotifyPart(part) => {
         match &**part {
            Part::Panel(panel) => panel.children.iter().flat_map(texts).collect(),
            _ => Vec::new(),
         }
      },
      _ => Vec::new(),
   }
}

#[test]
fn keys_play_favorites_and_their_own_sounds() {
   let _folder = Folder::with(&["a.mp3", "b.mp3", "c.mp3"]);
   keys::set_wanted(true);
   let wanted = || {
      let wanted = keys::wanted(&board()).into_iter();
      wanted.map(|(keys, id)| (keys.name(), id.unwrap_or_default())).collect::<Vec<_>>()
   };
   let own = |keys: &str, id: &str| (keys.to_owned(), id.to_owned());
   click(view::FAVORITE, 1);
   click(view::FAVORITE, 2);
   assert_eq!(wanted(), [own("Ctrl + Alt + Num 0", ""), own("Ctrl + Alt + Num 1", "b.mp3"), own("Ctrl + Alt + Num 2", "c.mp3")]);

   // The first try doesn't work, and nothing else gets keys until it's done.
   click(view::SOUND_MENU, 0);
   click(view::CHOOSE_KEYS, 0);
   assert!(keys::is_recording() && wanted().is_empty());
   keys::on_recorded(Keys { held: 0, key: b'H' });
   assert!(matches!(board().popup, Some((Popup::Keys(_, Some(_)), _))));
   keys::on_recorded(Keys { held: CTRL, key: b'H' });
   assert!(!keys::is_recording());
   assert_eq!(wanted()[3], own("Ctrl + H", "a.mp3"));

   // Own keys are more important than the number pad.
   board().saved.set_keys("a.mp3", Some(on_numpad(1)));
   assert_eq!(wanted()[1..], [own("Ctrl + Alt + Num 2", "c.mp3"), own("Ctrl + Alt + Num 1", "a.mp3")]);
   click(view::SOUND_MENU, 0);
   click(view::CHOOSE_KEYS, 0);
   click(view::REMOVE_KEYS, 0);
   assert_eq!(wanted()[1], own("Ctrl + Alt + Num 1", "b.mp3"));
}

#[test]
fn escape_closes_one_thing_at_a_time() {
   let _folder = Folder::with(&["horn.mp3"]);
   window::toggle();
   click(view::SOUND_MENU, 0);
   board().query = "horn".to_owned();
   let mut left = Vec::new();
   for _ in 0..3 {
      keys::on_key(0x1B, false);
      let board = board();
      left.push((board.popup.is_some(), !board.query.is_empty(), board.is_open));
   }
   assert_eq!(left, [(false, true, true), (false, false, true), (false, false, false)]);
}

#[test]
fn sliders_have_keys_of_their_own() {
   assert_eq!(view::slider_of(10_003), Some(3));
   assert_eq!(view::slider_of(view::PLAY), None);
   assert_eq!(view::scrollbar_of(view::PLAY), None);
}

#[test]
fn every_text_is_also_german() {
   let view = concat!(
      include_str!("../view/bar.rs"),
      include_str!("../view/head.rs"),
      include_str!("../view/lists.rs"),
      include_str!("../view/mod.rs"),
      include_str!("../view/small.rs"),
      include_str!("../view/sounds.rs"),
      include_str!("../changes.rs"),
      include_str!("../player.rs"),
   );
   let code = view.lines().filter(|line| !line.trim_start().starts_with("//") && !line.contains("log::"));
   let texts: Vec<_> = code.flat_map(|line| line.split('"').skip(1).step_by(2)).collect();
   let missing: Vec<_> = texts.iter().filter(|text| text.contains(' ') && german(text).is_none()).collect();
   assert_eq!(missing, [&"Num {number}"]);
}

#[test]
fn everything_fits_into_the_window() {
   let long = "Something that somebody has said once and that nobody will ever forget";
   let _folder = Folder::with(&["Airhorn.mp3", "bruh.wav", "notes.txt", "Memes/Vine.ogg", &format!("Memes/{long}.mp3")]);
   assert!(view::window().is_none());
   click(view::FAVORITE, 1);
   click(view::OPEN, 0);
   for is_german in [false, true] {
      set_german(is_german);
      for status in [Status::NoCall, Status::Muted, Status::Ready, Status::UnknownDiscord, Status::Failed] {
         status::set(status);
         let texts = texts(&view::window().unwrap());
         let cut: Vec<_> = texts.iter().filter(|text| text.contains('…')).collect();
         assert!(cut.len() == 1 && cut[0].starts_with("Something"), "{cut:?}");
         assert!(["Airhorn", "bruh", "Num 1", "Memes"].iter().all(|text| texts.iter().any(|shown| shown == text)));
         assert!(!texts.iter().any(|text| text == "notes"));
      }
      for list in 0..4 {
         click(view::OPEN_LIST, list);
         assert!(view::window().is_some());
      }
      for open in [view::SOUND_MENU, view::CHOOSE_FOLDER, view::SOUND_MENU, view::CHOOSE_KEYS, view::FOLDER_MENU] {
         click(open, if open == view::FOLDER_MENU { 3 } else { 1 });
         let texts = texts(&view::window().unwrap());
         assert!(texts.iter().filter(|text| text.contains('…')).all(|text| text.starts_with("Something")), "{texts:?}");
      }
      changes::close_popup();
      click(view::OPEN_LIST, 0);
   }
}
