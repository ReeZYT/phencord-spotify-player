use super::super::text::{
   fit,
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
   let line = "I still remember the night we missed the very last train home together";
   let rows = wrap(line, 14.0, 312.0, 2);
   assert_eq!(rows.len(), 2);
   assert_eq!(rows.join(" "), line);
   assert_eq!(wrap("Short", 14.0, 312.0, 2), ["Short"]);
   assert!(wrap("", 14.0, 312.0, 2).is_empty());

   // Too long even for two rows, or no room to break it.
   assert!(wrap(&line.repeat(3), 14.0, 312.0, 2)[1].ends_with('…'));
   assert_eq!(wrap(line, 14.0, 312.0, 1).len(), 1);
   assert!(wrap(&"a".repeat(99), 14.0, 312.0, 2)[0].ends_with('…'));
}
