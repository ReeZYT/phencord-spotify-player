//! LRCLIB's own format, a YAML file that can have a time for every word.
//! <https://github.com/tranxuanthang/lrcget/blob/main/LYRICSFILE_CONCEPT.md>

use serde_json::Value;

use super::{
   Line,
   Lyrics,
   Word,
   words,
};

pub(super) fn parse(yaml: &str) -> Option<Lyrics> {
   let file: Value = serde_yaml::from_str(yaml).ok()?;
   Lyrics::new(
      file["lines"]
         .as_array()?
         .iter()
         .filter_map(parse_line)
         .collect(),
   )
}

fn parse_line(line: &Value) -> Option<Line> {
   let at = line["start_ms"].as_u64()?;
   let timed: Option<Vec<Word>> = line["words"]
      .as_array()
      .filter(|words| !words.is_empty())
      .and_then(|words| words.iter().map(parse_word).collect());
   let words = timed.unwrap_or_else(|| {
      let text = line["text"].as_str().unwrap_or_default();
      words::guess(text.trim(), at, line["end_ms"].as_u64())
   });
   Some(Line { at, words })
}

fn parse_word(word: &Value) -> Option<Word> {
   Some(Word {
      at:   word["start_ms"].as_u64()?,
      text: word["text"].as_str()?.to_owned(),
   })
}

#[cfg(test)]
mod tests {
   use super::{
      super::tests::text,
      *,
   };

   const FILE: &str = "
version: '1.0'
metadata:
  title: 'Song'
lines:
  - text: \"Don't go\"
    start_ms: 1000
    end_ms: 3000
    words:
      - text: \"Don't \"
        start_ms: 1100
        end_ms: 1500
      - text: go
        start_ms: 2200
  - text: No times here
    start_ms: 3000
    end_ms: 5000
plain: |
  Don't go
";

   #[test]
   fn reads_the_time_of_every_word() {
      let lyrics = parse(FILE).unwrap();
      let current = lyrics.current(1_000);
      let next = lyrics.following(1_000).next().unwrap();
      assert_eq!(current.iter().map(|word| word.at).collect::<Vec<_>>(), [
         1_100, 2_200
      ]);
      assert_eq!(text(current), "Don't go");
      assert_eq!(text(next), "No times here");
      assert_eq!(next.len(), 3);
   }

   #[test]
   fn broken_files_have_no_lyrics() {
      assert_eq!(parse(""), None);
      assert_eq!(parse("lines: []"), None);
      assert_eq!(parse("lines: [{ text: 'no time' }]"), None);
      assert_eq!(parse("\t: ["), None);
   }
}
