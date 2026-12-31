//! Sounds, folders and favorites.

use std::{
   collections::BTreeSet,
   path::{
      Path,
      PathBuf,
   },
};

use serde_json::json;

use super::{
   super::{
      board::{
         self,
         List,
         Named,
         board,
      },
      changes::on_numpad,
      files::{
         self,
         clean_name,
         is_sound,
      },
      saved::Saved,
      view,
   },
   Folder,
   click,
   sounds,
};

#[test]
fn remembers_everything() {
   let saved = json!({
      "listens": false,
      "ownVolume": 40,
      "volumes": { "horn.mp3": 240 },
      "favorites": ["horn.mp3"],
      "recent": ["bruh.wav", "horn.mp3"],
      "keys": { "horn.mp3": on_numpad(5).number() },
   });
   assert_eq!(Saved::from_json(&saved).to_json(), saved);
   assert_eq!(Saved::from_json(&json!({})), Saved::DEFAULT);
   assert_eq!(board::slider_position(100), 0.25);
}

#[test]
fn only_shows_sounds() {
   assert!(is_sound(Path::new("a/Horn.MP3")));
   assert!(!is_sound(Path::new("a/desktop.ini")));
   assert!(!is_sound(Path::new("a/mp3")));
}

#[test]
fn names_work_on_windows() {
   assert_eq!(clean_name(" a/b: c?. ").as_deref(), Some("ab c"));
   assert_eq!(clean_name(".. "), None);
}

#[test]
fn folders_keep_what_belongs_to_their_sounds() {
   let _folder = Folder::with(&["horn.mp3", "Memes/bruh.wav"]);
   assert_eq!(sounds(), ["Memes/bruh.wav", "horn.mp3"]);
   click(view::FAVORITE, 0);
   click(10_000, 50);

   // Another name for the folder.
   click(view::OPEN_LIST, 3);
   assert_eq!(board().shown(), [0]);
   click(view::RENAME_OPENED, 0);
   assert_eq!(board().naming, Some((Named::Folder("Memes".to_owned()), "Memes".to_owned())));
   board().naming = Some((Named::Folder("Memes".to_owned()), "Funny".to_owned()));
   click(view::STOP, 0);
   assert_eq!(sounds(), ["Funny/bruh.wav", "horn.mp3"]);
   assert_eq!(board().list, List::Folder("Funny".to_owned()));

   // Out of the folder, and into it again.
   for (choice, id) in [(0, "bruh.wav"), (1, "Funny/bruh.wav")] {
      click(view::SOUND_MENU, 0);
      click(view::CHOOSE_FOLDER, 0);
      click(view::MOVE_TO, choice);
      let sound = board().sound(id);
      assert!(sound.is_favorite && sound.volume == 200, "{sound:?}");
      assert_eq!(sounds()[0], id);
   }

   // The sounds stay without it.
   click(view::FOLDER_MENU, 3);
   click(view::DELETE, 0);
   assert_eq!((sounds(), board().files.folders.len()), (vec!["bruh.wav".to_owned(), "horn.mp3".to_owned()], 0));
   let board = board();
   assert_eq!(board.list, List::All);
   assert_eq!(board.saved.favorites, BTreeSet::from(["bruh.wav".to_owned()]));
}

#[test]
fn never_replaces_a_file() {
   let _folder = Folder::with(&["horn.mp3", "Memes/horn.mp3"]);
   assert_eq!(files::move_sound("horn.mp3", Some("Memes"), "horn").unwrap(), "Memes/horn (2).mp3");
   assert_eq!(files::create_folder("Memes").unwrap(), "Memes (2)");
   assert_eq!(files::rename_folder("Memes", "memes").unwrap(), "memes");
   let horn = files::path_of("memes/horn.mp3").unwrap();
   assert_eq!(files::add(&[horn, PathBuf::from("notes.txt")], Some("memes")), 1);
   assert_eq!(files::scan().sounds.len(), 3);
}

#[test]
fn new_folders_get_their_name_right_away() {
   let _folder = Folder::with(&[]);
   click(view::NEW_FOLDER, 0);
   assert_eq!(board().naming, Some((Named::Folder("New folder".to_owned()), "New folder".to_owned())));
   assert_eq!(board().list, List::Folder("New folder".to_owned()));
}

#[test]
fn deleted_sounds_are_forgotten() {
   let _folder = Folder::with(&["horn.mp3"]);
   click(view::FAVORITE, 0);
   click(view::SOUND_MENU, 0);
   click(view::DELETE, 0);
   assert!(sounds().is_empty() && board().saved.favorites.is_empty());
}

#[test]
fn the_search_looks_everywhere() {
   let _folder = Folder::with(&["horn.mp3", "Memes/Airhorn.mp3", "Memes/bruh.wav"]);
   board().list = List::Favorites;
   board().query = " HORN".to_owned();
   assert_eq!(board().shown(), [0, 2]);
}
