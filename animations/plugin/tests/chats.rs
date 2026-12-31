use std::time::{
   Duration,
   SystemTime,
   UNIX_EPOCH,
};

use super::{
   super::places::Place,
   FRAME,
   Screen,
   hidden,
};

const CHAT: u64 = 1;
/// From the first days of Discord.
const OLD: u64 = 1000 << 22;

/// An id that Discord would use `ago` from now, with a `count` from the server.
fn id_from(ago: Duration, count: u64) -> u64 {
   let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap() - ago;
   ((now.as_millis() as u64 - 1_420_070_400_000) << 22) | count
}

/// Each message is drawn before the visit that is in it.
fn chat(chat: u64, visit: u64, ids: &[u64]) -> Vec<Place> {
   ids.iter().flat_map(|id| [Place::Message { chat, id: *id }, Place::Visit { chat, visit }]).collect()
}

fn messages(count: u64) -> Vec<u64> {
   (OLD..OLD + count).collect()
}

/// A chat that is open for a while.
fn open(ids: &[u64]) -> Screen {
   let mut screen = Screen::new();
   screen.settle(&chat(CHAT, 1, ids));
   screen.frame(Duration::from_secs(5), &chat(CHAT, 1, ids));
   screen
}

#[test]
fn nothing_of_a_new_chat_is_seen_too_early() {
   let mut screen = Screen::new();
   let places = chat(CHAT, 1, &messages(20));
   let looks = screen.frame(FRAME, &places);
   assert!(looks[0].is_none() && hidden(looks[1]), "the inside hides the first one");
   assert!(looks[2..].chunks(2).all(|look| hidden(look[0]) && look[1].is_none()));
   let looks = screen.frame(FRAME, &places);
   assert!(looks.chunks(2).all(|look| look[0].is_some() && look[1].is_none()));
}

#[test]
fn the_newest_message_is_the_first_one() {
   let mut screen = Screen::new();
   let places = chat(CHAT, 1, &messages(20));
   for _ in 0..10 {
      screen.frame(FRAME, &places);
   }
   let looks: Vec<_> = screen.frame(FRAME, &places).into_iter().step_by(2).map(Option::unwrap).collect();
   assert!(looks[19].shift[1] < looks[17].shift[1] && looks[17].shift[1] < looks[14].shift[1]);
   let took = screen.settle(&places);
   assert!(took < Duration::from_millis(500), "{took:?}");
}

#[test]
fn older_messages_do_not_move_when_you_scroll_up() {
   let mut screen = open(&messages(20));
   assert!(screen.is_still(&chat(CHAT, 1, &(OLD - 50..OLD + 10).collect::<Vec<_>>())));
}

#[test]
fn only_a_new_message_moves() {
   let mut ids = messages(5);
   let mut screen = open(&ids);
   ids.push(id_from(Duration::from_secs(1), 3));
   let looks = screen.frame(FRAME, &chat(CHAT, 1, &ids));
   assert!(looks[..10].iter().all(Option::is_none) && hidden(looks[10]));
   screen.settle(&chat(CHAT, 1, &ids));
   assert!(screen.is_still(&chat(CHAT, 1, &ids)));
}

#[test]
fn a_message_from_before_is_not_new() {
   let mut ids = messages(5);
   let mut screen = open(&ids);
   ids.push(id_from(Duration::from_secs(300), 3));
   assert!(screen.is_still(&chat(CHAT, 1, &ids)), "you scrolled down to it");
}

#[test]
fn your_own_message_moves_only_once() {
   // The first id can be anything, also a time that is later than the real one.
   let (now, later) = (id_from(Duration::from_secs(1), 0), id_from(Duration::ZERO, 7));
   let far = u64::MAX / 3;
   for (first, second, sent_ago) in [(now, later, 0), (now, later, 4), (3, 4, 0), (far, far + 1, 0)] {
      let sent_ago = Duration::from_secs(sent_ago);
      let ids = messages(5);
      let mut screen = open(&ids);
      let unsent = [&ids[..], &[first]].concat();
      let sent = [&ids[..], &[id_from(sent_ago, 5)]].concat();
      for _ in 0..12 {
         screen.frame(FRAME, &chat(CHAT, 1, &unsent));
      }
      let before = screen.frame(FRAME, &chat(CHAT, 1, &unsent))[10].unwrap();
      let after = screen.frame(FRAME, &chat(CHAT, 1, &sent))[10].unwrap();
      assert!(after.opacity >= before.opacity && after.shift[1] < before.shift[1], "{before:?} {after:?}");
      screen.settle(&chat(CHAT, 1, &sent));

      // The same, but it took so long to send that it stood still already.
      let next = [&sent[..], &[second]].concat();
      screen.settle(&chat(CHAT, 1, &next));
      screen.frame(Duration::from_secs(1), &chat(CHAT, 1, &next));
      let next = [&sent[..], &[id_from(Duration::ZERO, 9)]].concat();
      assert!(screen.is_still(&chat(CHAT, 1, &next)));
   }
}

#[test]
fn a_message_of_somebody_else_does_not_replace_yours() {
   let ids = messages(5);
   let mut screen = open(&ids);
   let yours = [&ids[..], &[id_from(Duration::from_secs(2), 1)]].concat();
   screen.settle(&chat(CHAT, 1, &yours));
   let both = [&yours[..], &[id_from(Duration::from_secs(1), 1)]].concat();
   let looks = screen.frame(FRAME, &chat(CHAT, 1, &both));
   assert!(looks[10].is_none() && hidden(looks[12]));
   screen.settle(&chat(CHAT, 1, &both));
}

#[test]
fn a_new_visit_of_the_same_chat_changes_nothing() {
   let mut screen = open(&messages(5));
   assert!(screen.is_still(&chat(CHAT, 2, &messages(5))));
   assert!(screen.is_still(&chat(CHAT, 2, &messages(5))));
}

#[test]
fn coming_back_to_a_chat_shows_it_again() {
   let mut screen = open(&messages(5));
   screen.settle(&chat(2, 2, &messages(3)));
   assert!(hidden(screen.frame(FRAME, &chat(CHAT, 3, &messages(5)))[2]));
   screen.settle(&chat(CHAT, 3, &messages(5)));
   screen.settle(&[Place::Friends]);
   assert!(hidden(screen.frame(FRAME, &chat(CHAT, 4, &messages(5)))[2]));
}

#[test]
fn a_thread_beside_the_chat_does_not_restart_it() {
   let mut screen = open(&messages(5));
   let both = [chat(CHAT, 1, &messages(5)), chat(2, 2, &messages(3))].concat();
   let looks = screen.frame(FRAME, &both);
   assert!(looks[..10].iter().all(Option::is_none), "the chat was there already");
   assert!(hidden(looks[12]), "the thread is new");
   screen.settle(&both);
   for _ in 0..20 {
      assert!(screen.is_still(&both));
   }
}

#[test]
fn the_date_fades_with_the_chat() {
   let mut screen = Screen::new();
   let places = [chat(CHAT, 1, &messages(2)), vec![Place::Divider { chat: CHAT, id: 1 }]].concat();
   assert!(hidden(screen.frame(FRAME, &places)[4]));
   screen.settle(&places);
   assert!(screen.is_still(&places));
}

#[test]
fn messages_that_are_a_bit_late_still_come_in() {
   // Those above the first unread one.
   let mut screen = Screen::new();
   for _ in 0..20 {
      screen.frame(FRAME, &chat(CHAT, 1, &messages(20)));
   }
   let all: Vec<_> = (OLD - 5..OLD + 20).collect();
   let looks = screen.frame(FRAME, &chat(CHAT, 1, &all));
   assert!(looks[0].is_some_and(|look| look.opacity < 0.5), "{:?}", looks[0]);
   screen.settle(&chat(CHAT, 1, &all));
}
