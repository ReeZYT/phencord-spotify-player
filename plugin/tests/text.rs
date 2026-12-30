use super::super::text::{
   fit,
   plain,
   time,
   wrap,
};

#[test]
fn formats_times() {
   assert_eq!(time(86_400), "1:26");
   assert_eq!(time(222_000), "3:42");
   assert_eq!(time(3_723_000), "1:02:03");
}

#[test]
fn shortens_long_titles() {
   assert_eq!(fit("Late Train Home", 16.0, 232.0), "Late Train Home");
   assert_eq!(fit("", 16.0, 232.0), "");

   let long = "The Unbearably Long Name of a Song That Does Not End (Remastered 2011)";
   let short = fit(long, 16.0, 232.0);
   assert!(short.ends_with('…') && short.chars().count() < 30, "{short}");
   assert!(long.starts_with(short.trim_end_matches('…')));

   // Japanese characters are much wider.
   assert!(fit("夜に駆ける夜に駆ける夜に駆ける夜に駆ける", 16.0, 232.0).ends_with('…'));
}

#[test]
fn wraps_long_lines_between_words() {
   let rows_of = |line: &str, max_rows| -> Vec<String> {
      let rows = wrap(line.split_inclusive(' '), 14.0, 312.0, max_rows);
      rows.into_iter().map(|row| row.concat()).collect()
   };
   let line = "I still remember the night we missed the very last train home together";
   let rows = rows_of(line, 2);
   assert_eq!(rows.len(), 2);
   assert_eq!(rows.concat(), line);
   assert_eq!(rows_of("Short", 2), ["Short"]);
   assert!(rows_of("", 2).is_empty());

   // Too long even for two rows, or no room to break it.
   let rows = rows_of(&format!("{line} {line}"), 2);
   assert!(rows.len() == 2 && rows[1].ends_with('…'), "{rows:?}");
   assert_eq!(rows_of(line, 1).len(), 1);
   assert!(rows_of(&"a".repeat(99), 2)[0].ends_with('…'));
}

#[test]
fn compares_texts_without_accents() {
   assert_eq!(plain("Über ÇA, Straße & İyi"), "uber ca, strasse & iyi");
   assert_eq!(plain("夜に駆ける 7"), "夜に駆ける 7");
}
