//! Lyrics that run along with the song.
//!
//! - `finder` gets them in the background, once per song
//! - `lrclib` is where they come from
//! - `choice` picks the best ones if there are several
//! - `lrc` and `lyricsfile` read the two formats that are used there
//! - `words` splits lines into words and guesses when each one is sung

mod choice;
mod finder;
mod lrc;
mod lrclib;
mod lyricsfile;
mod words;

pub(super) use finder::Finder;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Word {
   /// When it starts, in ms.
   pub(super) at:   u64,
   /// With the space behind it, if there is one.
   pub(super) text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Line {
   /// When it starts, in ms.
   at:    u64,
   /// Empty while nobody sings.
   words: Vec<Word>,
}

/// All lines in the order they are sung. Empty while we are still looking for
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Lyrics {
   lines: Vec<Line>,
}

impl Lyrics {
   /// `None` if there isn't a single word in it.
   fn new(mut lines: Vec<Line>) -> Option<Self> {
      lines.sort_by_key(|line| line.at);
      let has_words = lines.iter().any(|line| !line.words.is_empty());
      has_words.then_some(Self { lines })
   }

   /// The line at this position and the one after it. Both are empty if there
   /// is none.
   pub(super) fn at(&self, position: u64) -> (&[Word], &[Word]) {
      let next = self.next_line(position);
      let words = |index: usize| self.lines.get(index).map_or(&[][..], |line| &line.words);
      (next.checked_sub(1).map_or(&[], words), words(next))
   }

   /// When the next word or line starts.
   pub(super) fn next_change(&self, position: u64) -> Option<u64> {
      let next_word = self.at(position).0.iter().map(|word| word.at);
      let next_line = self.lines.get(self.next_line(position)).map(|line| line.at);
      next_word.chain(next_line).filter(|&at| at > position).min()
   }

   fn next_line(&self, position: u64) -> usize {
      self.lines.partition_point(|line| line.at <= position)
   }
}

#[cfg(test)]
pub(super) mod tests {
   use super::*;

   pub(in super::super) fn from_lrc(lrc: &str) -> Lyrics {
      lrc::parse(lrc).expect("lyrics")
   }

   pub(super) fn text(words: &[Word]) -> String {
      words.iter().map(|word| word.text.as_str()).collect()
   }

   #[test]
   fn follows_the_song() {
      let lyrics = from_lrc("[00:10.50]One\n[00:12.00]\n[01:02.25]Two");
      let at = |position| {
         let (current, next) = lyrics.at(position);
         (text(current), text(next))
      };
      let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
      assert_eq!(at(0), pair("", "One"));
      assert_eq!(at(10_499), pair("", "One"));
      assert_eq!(at(10_500), pair("One", ""));
      assert_eq!(at(12_000), pair("", "Two"));
      assert_eq!(at(999_999), pair("Two", ""));
   }

   #[test]
   fn knows_when_the_next_word_starts() {
      let word = |at, text: &str| {
         Word {
            at,
            text: text.to_owned(),
         }
      };
      let line = |at, words| Line { at, words };
      let lyrics = Lyrics::new(vec![
         line(1_000, vec![word(1_000, "One "), word(1_400, "two")]),
         line(3_000, vec![word(3_100, "three")]),
      ])
      .unwrap();
      assert_eq!(lyrics.next_change(0), Some(1_000));
      assert_eq!(lyrics.next_change(1_000), Some(1_400));
      assert_eq!(lyrics.next_change(1_400), Some(3_000));
      assert_eq!(lyrics.next_change(3_000), Some(3_100));
      assert_eq!(lyrics.next_change(3_100), None);
   }
}
