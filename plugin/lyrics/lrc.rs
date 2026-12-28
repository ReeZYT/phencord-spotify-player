//! The LRC format. Every line has its time in front, but the words don't:
//! `[01:26.40]Some words`

use super::{
   Line,
   Lyrics,
   words,
};

/// `None` if there isn't a single line with a time.
pub(super) fn parse(lrc: &str) -> Option<Lyrics> {
   let mut lines: Vec<(u64, &str)> = lrc.lines().flat_map(parse_line).collect();
   lines.sort_by_key(|&(at, _)| at);
   let ends = lines.iter().skip(1).map(|&(at, _)| Some(at)).chain([None]);
   let with_words = |(&(at, text), end)| {
      Line {
         at,
         words: words::guess(text, at, end),
      }
   };
   Lyrics::new(lines.iter().zip(ends).map(with_words).collect())
}

/// A line that is sung more than once can have several times in front.
fn parse_line(line: &str) -> Vec<(u64, &str)> {
   let mut text = line.trim();
   let mut times = Vec::new();
   while let Some((tag, rest)) = text.strip_prefix('[').and_then(|r| r.split_once(']')) {
      // Something like `[ar:Artist]`, or a line that just starts with a
      // bracket.
      let Some(time) = parse_time(tag) else {
         break;
      };
      times.push(time);
      text = rest.trim_start();
   }
   times.into_iter().map(|at| (at, text)).collect()
}

/// `01:26.40` to ms.
fn parse_time(tag: &str) -> Option<u64> {
   let (minutes, seconds) = tag.split_once(':')?;
   let minutes: u64 = minutes.parse().ok().filter(|&m| m < 1_000)?;
   let seconds: f64 = seconds.parse().ok()?;
   (0.0..60.0)
      .contains(&seconds)
      .then(|| minutes * 60_000 + (seconds * 1_000.0).round() as u64)
}

#[cfg(test)]
mod tests {
   use super::{
      super::tests::text,
      *,
   };

   #[test]
   fn repeats_lines_with_several_times() {
      let lyrics = parse("[ar:Me]\n[00:01.00][00:03.00] Again\n[00:02.00][softly] Once").unwrap();
      let current = |position| text(lyrics.current(position));
      assert_eq!([current(999), current(1_000)], ["", "Again"]);
      assert_eq!([current(2_000), current(3_000)], ["[softly] Once", "Again"]);
   }

   #[test]
   fn needs_lines_with_times() {
      assert_eq!(parse(""), None);
      assert_eq!(parse("Just\nwords"), None);
      assert_eq!(parse("[00:01.00]\n[00:99.00]no real time"), None);
   }
}
