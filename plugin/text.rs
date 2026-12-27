//! Times and lines that fit.

/// `1:26`, from an hour on `1:02:03`.
pub(super) fn time(ms: u64) -> String {
   let all = ms / 1_000;
   let (hours, minutes, seconds) = (all / 3_600, all / 60 % 60, all % 60);
   if hours > 0 {
      format!("{hours}:{minutes:02}:{seconds:02}")
   } else {
      format!("{minutes}:{seconds:02}")
   }
}

/// How wide a letter is, in parts of the font size. Discord draws the text and
/// says no widths, so this is rather too much than too little.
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

/// `text` in at most `room` pixels, with an ellipsis where it was cut.
pub(super) fn fit(text: &str, size: f32, room: f32) -> String {
   let room = room / size;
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
