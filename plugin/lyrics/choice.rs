//! Picks the best lyrics out of many entries for the same song.
//!
//! Anyone can add lyrics to LRCLIB, and some are made for a recording that
//! starts a few seconds earlier or later. The length doesn't show that, a song
//! can also just end differently. So the entries vote: what most of them agree
//! on is right.

use std::collections::HashMap;

use super::Lyrics;

/// Entries agree if their lines start at about the same time.
const MAX_OFFSET_MS: u64 = 1_000;
/// Fewer lines than this in common say nothing.
const MIN_COMMON_LINES: usize = 3;

pub(super) struct Entry {
   /// How much longer or shorter than our song, in seconds.
   pub(super) difference: f64,
   pub(super) lyrics:     Lyrics,
   /// Whether every word has a real time.
   pub(super) has_words:  bool,
}

pub(super) fn best(mut entries: Vec<Entry>) -> Option<Lyrics> {
   // From here on the first one is always the closest in length.
   entries.sort_by(|a, b| a.difference.total_cmp(&b.difference));
   let times: Vec<_> = entries
      .iter()
      .map(|entry| line_times(&entry.lyrics))
      .collect();
   let agreeing = |with: usize| -> Vec<usize> {
      (0..times.len())
         .filter(|&other| other == with || agree(&times[with], &times[other]))
         .collect()
   };
   let groups = (0..times.len()).map(agreeing);
   let winners = groups.reduce(|best, group| {
      if group.len() > best.len() {
         group
      } else {
         best
      }
   })?;
   let index = winners
      .iter()
      .copied()
      .find(|&index| entries[index].has_words)
      .or_else(|| winners.first().copied())?;
   Some(entries.swap_remove(index).lyrics)
}

/// When each line is sung for the first time. Only letters and digits count,
/// everyone writes the rest differently.
fn line_times(lyrics: &Lyrics) -> HashMap<String, u64> {
   let mut times = HashMap::new();
   for line in &lyrics.lines {
      let text: String = line
         .words
         .iter()
         .map(|word| letters_of(&word.text))
         .collect();
      if !text.is_empty() {
         times.entry(text).or_insert(line.at);
      }
   }
   times
}

pub(super) fn letters_of(text: &str) -> String {
   text
      .chars()
      .filter(|c| c.is_alphanumeric())
      .flat_map(char::to_lowercase)
      .collect()
}

fn agree(a: &HashMap<String, u64>, b: &HashMap<String, u64>) -> bool {
   let mut offsets: Vec<u64> = a
      .iter()
      .filter_map(|(text, time)| Some(time.abs_diff(*b.get(text)?)))
      .collect();
   offsets.sort_unstable();
   offsets.len() >= MIN_COMMON_LINES && offsets[offsets.len() / 2] <= MAX_OFFSET_MS
}

#[cfg(test)]
mod tests {
   use super::{
      super::tests::{
         from_lrc,
         text,
      },
      *,
   };

   /// The first line says which entry it is, the others are the same
   /// everywhere.
   fn entry(name: &str, difference: f64, start: u64, has_words: bool) -> Entry {
      let lines = [
         name,
         "I didn't hear",
         "I wonder how",
         "And I don't",
         "It might",
      ];
      let lrc: Vec<String> = lines
         .iter()
         .zip(start..)
         .map(|(line, second)| format!("[00:{second:02}.00]{line}"))
         .collect();
      Entry {
         difference,
         lyrics: from_lrc(&lrc.join("\n")),
         has_words,
      }
   }

   fn best_name(entries: Vec<Entry>) -> Option<String> {
      best(entries).map(|lyrics| text(&lyrics.lines[0].words))
   }

   #[test]
   fn the_majority_is_right() {
      // Like "Here With Me" by Dido, where the closest length starts too early.
      let entries = vec![
         entry("early", 1.0, 13, false),
         entry("early too", 4.0, 13, false),
         entry("right", 6.0, 18, false),
         entry("right with words", 6.0, 18, true),
         entry("also right", 6.0, 18, false),
      ];
      assert_eq!(best_name(entries).as_deref(), Some("right with words"));
   }

   #[test]
   fn the_closest_length_wins_a_tie() {
      let entries = vec![entry("far", 5.0, 18, true), entry("close", 0.5, 13, false)];
      assert_eq!(best_name(entries).as_deref(), Some("close"));
      assert_eq!(best_name(Vec::new()), None);
   }

   #[test]
   fn does_not_care_how_it_is_written() {
      let a = line_times(&from_lrc(
         "[00:01.00]Don't go\n[00:02.00]Oh, I am\n[00:03.00]Two",
      ));
      let b = line_times(&from_lrc(
         "[00:01.40]dont go!\n[00:02.40]Oh I am\n[00:03.40]two",
      ));
      let other = line_times(&from_lrc(
         "[00:01.00]Something\n[00:02.00]else\n[00:03.00]entirely",
      ));
      assert!(agree(&a, &b));
      assert!(!agree(&a, &other));
   }
}
