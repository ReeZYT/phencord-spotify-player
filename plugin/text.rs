//! Formatting of times and long titles.

/// `1:26`, or `1:02:03` for more than an hour.
pub(crate) fn time(ms: u64) -> String {
   let all = ms / 1_000;
   let (hours, minutes, seconds) = (all / 3_600, all / 60 % 60, all % 60);
   if hours > 0 {
      format!("{hours}:{minutes:02}:{seconds:02}")
   } else {
      format!("{minutes}:{seconds:02}")
   }
}

/// Small letters without accents, for comparing texts.
pub(crate) fn plain(text: &str) -> String {
   let mut plain = String::with_capacity(text.len());
   for c in text.chars().flat_map(char::to_lowercase) {
      match c {
         'à'..='å' | 'ā' | 'ă' | 'ą' => plain.push('a'),
         'ç' | 'ć' | 'č' => plain.push('c'),
         'è'..='ë' | 'ē' | 'ę' | 'ě' => plain.push('e'),
         'ğ' => plain.push('g'),
         'ì'..='ï' | 'ī' | 'ı' => plain.push('i'),
         'ł' => plain.push('l'),
         'ñ' | 'ń' | 'ň' => plain.push('n'),
         'ò'..='ö' | 'ø' | 'ō' | 'ő' => plain.push('o'),
         'ř' => plain.push('r'),
         'ś' | 'ş' | 'š' => plain.push('s'),
         'ß' => plain.push_str("ss"),
         'ù'..='ü' | 'ū' | 'ů' | 'ű' => plain.push('u'),
         'ý' | 'ÿ' => plain.push('y'),
         'ź' | 'ż' | 'ž' => plain.push('z'),
         // What is left of letters like İ.
         '\u{300}'..='\u{36F}' => {},
         c => plain.push(c),
      }
   }
   plain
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

/// The most that the text needs in this size.
pub(super) fn width(text: &str, font_size: f32) -> f32 {
   width_of_text(text) * font_size
}

/// How many days ago that was, both are in ms since 1970 or a date like `2026-12-30`.
pub(super) fn days_since(date: &str, now: u64) -> Option<u64> {
   let mut parts = date.get(..10)?.split('-').map(|part| part.parse::<i64>().ok());
   let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
   // March is the first month, so the day that isn't always there is the last one.
   let (year, month) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
   let days = 365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day - 719_469;
   u64::try_from((now / 86_400_000) as i64 - days).ok()
}

/// Shortens `text` with an ellipsis if it's wider than `width` pixels.
pub(crate) fn fit(text: &str, font_size: f32, width: f32) -> String {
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

/// Puts words into rows of at most `width` pixels. What doesn't fit into
/// `max_rows` is cut off.
pub(super) fn wrap<'a>(
   words: impl IntoIterator<Item = &'a str>,
   font_size: f32,
   width: f32,
   max_rows: usize,
) -> Vec<Vec<String>> {
   let room = width / font_size;
   let mut rows: Vec<Vec<String>> = Vec::new();
   let mut used = 0.0;
   for word in words {
      let fits = !rows.is_empty() && used + width_of_text(word.trim_end()) <= room;
      if !fits {
         if rows.len() == max_rows {
            if let Some(last) = rows.last_mut() {
               shorten(last, room);
            }
            break;
         }
         rows.push(Vec::new());
         used = 0.0;
      }
      if let Some(row) = rows.last_mut() {
         row.push(fit(word, font_size, width));
         used += width_of_text(word);
      }
   }
   rows
}

/// Ends the row with an ellipsis, and removes words until there's room for it.
fn shorten(row: &mut Vec<String>, room: f32) {
   while row.len() > 1 && width_of_text(row.concat().trim_end()) + width_of('…') > room {
      row.pop();
   }
   if let Some(last) = row.last_mut().filter(|last| !last.ends_with('…')) {
      last.truncate(last.trim_end().len());
      last.push('…');
   }
}

/// About how wide it really is, so without being careful. The longest titles that we
/// looked at in Discord were 0.86 times as wide as `width_of` says.
pub(super) fn real_width(text: &str, font_size: f32) -> f32 {
   0.87 * width_of_text(text) * font_size
}

fn width_of_text(text: &str) -> f32 {
   text.chars().map(width_of).sum()
}
