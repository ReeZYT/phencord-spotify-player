//! Formatting of times and long titles.

/// `1:26`, or `1:02:03` for more than an hour.
pub(super) fn time(ms: u64) -> String {
   let all = ms / 1_000;
   let (hours, minutes, seconds) = (all / 3_600, all / 60 % 60, all % 60);
   if hours > 0 {
      format!("{hours}:{minutes:02}:{seconds:02}")
   } else {
      format!("{minutes}:{seconds:02}")
   }
}

/// Rough width of a character relative to the font size. We can't measure text in
/// Discord, so these are a bit too wide on purpose.
fn width_of(c: char) -> f32 {
   match c {
      'i' | 'j' | 'l' | 'I' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' | '’' => 0.29,
      ' ' | 'f' | 'r' | 't' | '(' | ')' | '[' | ']' | '-' | '/' | '"' => 0.39,
      'm' | 'w' | 'M' | 'W' | '@' | '%' | '&' | '—' | '…' => 0.92,
      'A'..='Z' => 0.70,
      '\u{1100}'.. => 1.05,
      _ => 0.58,
   }
}

/// Shortens `text` with an ellipsis if it's wider than `width` pixels.
pub(super) fn fit(text: &str, font_size: f32, width: f32) -> String {
   let room = width / font_size;
   let mut used = 0.0;
   let mut keep = 0;
   for (at, c) in text.char_indices() {
      used += width_of(c);
      if used > room {
         return format!("{}…", text[..keep].trim_end());
      }
      if used + width_of('…') <= room {
         keep = at + c.len_utf8();
      }
   }
   text.to_owned()
}

/// Splits `text` between words into rows of at most `width` pixels. What
/// doesn't fit into `max_rows` is cut off.
pub(super) fn wrap(text: &str, font_size: f32, width: f32, max_rows: usize) -> Vec<String> {
   let fits = |row: &str| row.chars().map(width_of).sum::<f32>() * font_size <= width;
   let mut rows = Vec::new();
   let mut rest = text.trim();
   while !rest.is_empty() && rows.len() < max_rows {
      let is_last = rows.len() + 1 == max_rows;
      let end_of_row = rest
         .match_indices(' ')
         .map(|(at, _)| at)
         .take_while(|&at| fits(&rest[..at]))
         .last();
      let (row, left) = match end_of_row {
         Some(at) if !is_last && !fits(rest) => rest.split_at(at),
         _ => (rest, ""),
      };
      rows.push(fit(row, font_size, width));
      rest = left.trim_start();
   }
   rows
}
