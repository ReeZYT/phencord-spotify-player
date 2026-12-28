//! Most lyrics only say when a line starts. This guesses the time of the words
//! in it: long words take longer, and all of them have to fit before the next
//! line.

use super::Word;

/// Longest time for one letter. Without it the words would crawl if there's a
/// long break after the line.
const MAX_MS_PER_LETTER: u64 = 170;
/// Singers need a moment to breathe before the next line.
const SUNG_PERCENT: u64 = 90;

/// `end` is when the next line starts.
pub(super) fn guess(text: &str, at: u64, end: Option<u64>) -> Vec<Word> {
   let words = split(text);
   let letters: u64 = words.iter().map(|word| length(word)).sum();
   let longest = letters * MAX_MS_PER_LETTER;
   let duration = end.map_or(longest, |end| {
      longest.min(end.saturating_sub(at) * SUNG_PERCENT / 100)
   });
   let mut before = 0;
   words
      .into_iter()
      .map(|word| {
         let start = at + duration * before / letters.max(1);
         before += length(word);
         Word {
            at:   start,
            text: word.to_owned(),
         }
      })
      .collect()
}

fn length(word: &str) -> u64 {
   word.chars().count() as u64
}

/// Splits after every space. Chinese and Japanese have none, so there it's
/// after every character.
fn split(text: &str) -> Vec<&str> {
   let mut words = Vec::new();
   let mut start = 0;
   let mut chars = text.char_indices().peekable();
   while let Some((_, c)) = chars.next() {
      let end = chars.peek().map_or(text.len(), |&(at, _)| at);
      let next_is_space = chars.peek().is_some_and(|(_, next)| next.is_whitespace());
      let is_end = c.is_whitespace() || is_east_asian(c) || end == text.len();
      if is_end && !next_is_space {
         words.push(&text[start..end]);
         start = end;
      }
   }
   words
}

fn is_east_asian(c: char) -> bool {
   matches!(c, '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}')
}

#[cfg(test)]
mod tests {
   use super::*;

   fn times(text: &str, end: Option<u64>) -> Vec<u64> {
      guess(text, 1_000, end).iter().map(|word| word.at).collect()
   }

   #[test]
   fn splits_into_words() {
      assert_eq!(split("Now I  can't"), ["Now ", "I  ", "can't"]);
      assert_eq!(split("夜に go"), ["夜", "に ", "go"]);
      assert!(split("").is_empty());
   }

   #[test]
   fn long_words_take_longer() {
      // 10 letters with the spaces, in 90% of a second.
      assert_eq!(times("a bbbb ccc", Some(2_000)), [1_000, 1_180, 1_630]);
   }

   #[test]
   fn does_not_crawl_through_a_break() {
      let last = MAX_MS_PER_LETTER * 2 + 1_000;
      assert_eq!(times("a b", Some(60_000)), [1_000, last]);
      assert_eq!(times("a b", None), [1_000, last]);
   }
}
