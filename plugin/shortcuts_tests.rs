use super::*;

#[test]
fn only_takes_keys_that_nobody_types() {
   let keys = |held, key| Keys { held, key };
   assert_eq!(keys(CTRL | ALT, b'P').name(), "Ctrl + Alt + P");
   assert_eq!(keys(0, 0x74).name(), "F5");
   let is_fine = |held, key| keys(held, key).problem().is_none();
   assert!(is_fine(CTRL, b'P') && is_fine(ALT, 0x27) && is_fine(0, 0x74) && is_fine(CTRL, 0xBB));
   assert!(!is_fine(0, b'P') && !is_fine(SHIFT, b'P'));
   assert!(!is_fine(CTRL, 0x7B), "F12 belongs to Windows");
   assert_eq!(Keys::from_number(keys(CTRL, b'P').number().into()), Some(keys(CTRL, b'P')));
   assert_eq!(Keys::from_number(0), None);
}

#[test]
fn the_same_keys_only_do_one_thing() {
   let play = Keys { held: CTRL, key: b'P' };
   let mut chosen = Chosen::default();
   change(&mut chosen, choose(0, play.number()).arg);
   change(&mut chosen, choose(3, play.number()).arg);
   assert_eq!(chosen, [None, None, None, Some(play), None]);
   change(&mut chosen, choose(3, 0).arg);
   change(&mut chosen, choose(9, play.number()).arg);
   assert_eq!(chosen, Chosen::default());
}

#[test]
fn waits_for_the_keys() {
   let _lock = super::super::tests::lock();
   let press = |held, key| on_recorded(Keys { held, key });
   record(1);
   press(CTRL, 0x11);
   assert_eq!(status(1), Status::Recording(None), "Ctrl alone is not enough");
   press(0, b'P');
   assert!(matches!(status(1), Status::Recording(Some(_))));
   press(0, ESCAPE);
   assert_eq!(status(1), Status::Normal);
   record(1);
   record(1);
   assert!(!is_recording(), "the second click stops it");
   set_taken(vec![2]);
   assert_eq!(status(2), Status::Taken);
   set_taken(Vec::new());
}
