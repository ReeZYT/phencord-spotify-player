use std::{
   fs,
   path::Path,
};

use super::*;

/// Every Rust file of the plugin except the German texts, in one string.
fn code(folder: &Path) -> String {
   let mut all = String::new();
   for entry in fs::read_dir(folder).unwrap().flatten() {
      let path = entry.path();
      if path.is_dir() {
         all += &code(&path);
      } else if path.extension().is_some_and(|end| end == "rs") && !path.ends_with("german.rs") {
         all += &fs::read_to_string(path).unwrap();
      }
   }
   all
}

/// The English texts in `german.rs`, as they are written there.
fn known() -> Vec<&'static str> {
   let lines = include_str!("german.rs").lines().map(str::trim_start);
   lines.filter_map(|line| line.strip_prefix('"')?.split_once("\" => ")).map(|(text, _)| text).collect()
}

#[test]
fn has_no_outdated_texts() {
   let code = code(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/spotify_player"));
   let known = known();
   assert!(known.len() > 100);
   let outdated: Vec<_> = known.into_iter().filter(|text| !code.contains(&format!("\"{text}\""))).collect();
   assert!(outdated.is_empty(), "nobody says this anymore: {outdated:?}");
}

#[test]
fn keeps_the_gaps() {
   for text in known() {
      let text = text.replace("\\\"", "\"");
      let translated = german(&text).expect("it's in there");
      assert_eq!(text.contains("{}"), translated.contains("{}"), "{text}");
   }
}

#[test]
fn understands_what_windows_says() {
   assert_eq!(Language::from_code("de-AT"), Some(Language::German));
   assert_eq!(Language::from_code("en"), Some(Language::English));
   assert_eq!(Language::from_code("fr-FR"), None);
}

#[test]
fn says_it_in_the_chosen_language() {
   let _lock = super::super::tests::lock();
   assert_eq!(say("Your Library"), "Your Library");
   set(Language::German);
   assert_eq!(say("Your Library"), "Bibliothek");
   assert_eq!(say_with("{} songs", 7), "7 Songs");
   assert_eq!(say("Late Train Home"), "Late Train Home");
   set(Language::English);
}
