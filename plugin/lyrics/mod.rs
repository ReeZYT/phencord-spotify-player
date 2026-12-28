//! Lyrics that run along with the song.
//!
//! - `lrclib` downloads them
//! - `finder` does that in the background, once per song
//!
//! This file reads the LRC format, where every line has its time in front:
//! `[01:26.40]Some words`

mod finder;
mod lrclib;

pub(super) use finder::Finder;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Line {
   /// When it starts, in ms.
   at:   u64,
   /// Empty while nobody sings.
   text: String,
}

/// All lines in the order they are sung. Empty while we are still looking for
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Lyrics {
   lines: Vec<Line>,
}

impl Lyrics {
   /// `None` if there isn't a single line with a time.
   pub(super) fn parse(lrc: &str) -> Option<Self> {
      let mut lines: Vec<Line> = lrc.lines().flat_map(parse_line).collect();
      lines.sort_by_key(|line| line.at);
      lines
         .iter()
         .any(|line| !line.text.is_empty())
         .then_some(Self { lines })
   }

   /// The line at this position and the one after it. Both are empty if there
   /// is none.
   pub(super) fn at(&self, position: u64) -> (&str, &str) {
      let next = self.next_index(position);
      let text = |index: usize| self.lines.get(index).map_or("", |line| line.text.as_str());
      (next.checked_sub(1).map_or("", text), text(next))
   }

   /// When the next line starts.
   pub(super) fn next_change(&self, position: u64) -> Option<u64> {
      self
         .lines
         .get(self.next_index(position))
         .map(|line| line.at)
   }

   fn next_index(&self, position: u64) -> usize {
      self.lines.partition_point(|line| line.at <= position)
   }
}

/// A line that is sung more than once can have several times in front.
fn parse_line(line: &str) -> Vec<Line> {
   let mut rest = line.trim();
   let mut times = Vec::new();
   while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
      // Something like `[ar:Artist]`, or a line that just starts with a
      // bracket.
      let Some(time) = parse_time(tag) else {
         break;
      };
      times.push(time);
      rest = after.trim_start();
   }
   let line_at = |at| {
      Line {
         at,
         text: rest.to_owned(),
      }
   };
   times.into_iter().map(line_at).collect()
}

/// `01:26.40` to ms.
fn parse_time(tag: &str) -> Option<u64> {
   let (minutes, seconds) = tag.split_once(':')?;
   let minutes: u64 = minutes.parse().ok()?;
   let seconds: f64 = seconds.parse().ok()?;
   (0.0..60.0)
      .contains(&seconds)
      .then(|| minutes * 60_000 + (seconds * 1_000.0).round() as u64)
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn follows_the_song() {
      let lyrics =
         Lyrics::parse("[ar:Somebody]\n[00:10.50] One\n[00:12.00]\n[01:02.25]Two").unwrap();
      assert_eq!(lyrics.at(0), ("", "One"));
      assert_eq!(lyrics.at(10_499), ("", "One"));
      assert_eq!(lyrics.at(10_500), ("One", ""));
      assert_eq!(lyrics.at(12_000), ("", "Two"));
      assert_eq!(lyrics.at(999_999), ("Two", ""));
      assert_eq!(lyrics.next_change(0), Some(10_500));
      assert_eq!(lyrics.next_change(12_000), Some(62_250));
      assert_eq!(lyrics.next_change(62_250), None);
   }

   #[test]
   fn repeats_lines_with_several_times() {
      let lyrics = Lyrics::parse("[00:01.00][00:03.00]Again\n[00:02.00][whispered] Once").unwrap();
      assert_eq!(lyrics.at(1_000), ("Again", "[whispered] Once"));
      assert_eq!(lyrics.at(2_000), ("[whispered] Once", "Again"));
   }

   #[test]
   fn needs_lines_with_times() {
      assert_eq!(Lyrics::parse(""), None);
      assert_eq!(Lyrics::parse("Just\nwords"), None);
      assert_eq!(Lyrics::parse("[00:01.00]\n[00:99.00]no real time"), None);
   }
}
