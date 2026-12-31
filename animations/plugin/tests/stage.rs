use std::time::Duration;

use super::{
   super::{
      places::Place,
      stage::Wanted,
   },
   ALL,
   FRAME,
   Screen,
   hidden,
};

const HOME: Place = Place::DirectMessages;
const A: Place = Place::Channels { server: 1 };
const B: Place = Place::Channels { server: 2 };

fn channels(ids: std::ops::Range<u64>) -> impl Iterator<Item = Place> {
   ids.map(Place::Channel)
}

#[test]
fn channels_come_one_after_another() {
   let mut screen = Screen::new();
   let places: Vec<_> = [A].into_iter().chain(channels(0..30)).collect();
   assert!(screen.frame(FRAME, &places).into_iter().all(hidden), "you see them before they move");

   for _ in 0..8 {
      screen.frame(FRAME, &places);
   }
   let looks = screen.frame(FRAME, &places);
   let shift = |row: usize| looks[row].unwrap().shift[0];
   assert!(shift(1) > shift(3) && shift(3) > shift(5), "the first one has to be ahead");
   assert_eq!(shift(15), shift(30), "after a few rows they come together");

   let took = screen.settle(&places);
   assert!(took < Duration::from_millis(500), "{took:?}");
}

#[test]
fn voice_channels_do_not_wait_for_the_text_channels() {
   let mut screen = Screen::new();
   let places: Vec<_> = [A].into_iter().chain(channels(0..9)).chain([Place::VoiceChannel(1)]).collect();
   for _ in 0..9 {
      screen.frame(FRAME, &places);
   }
   let looks = screen.frame(FRAME, &places);
   assert_eq!(looks[1], looks[10]);
   screen.settle(&places);
}

#[test]
fn rows_that_you_scroll_to_are_just_there() {
   let mut screen = Screen::new();
   screen.settle(&[&[A], &channels(0..30).collect::<Vec<_>>()[..]].concat());
   assert!(screen.is_still(&[&[A], &channels(20..60).collect::<Vec<_>>()[..]].concat()));
}

#[test]
fn each_server_comes_in_again() {
   let mut screen = Screen::new();
   for server in [A, B, HOME, A] {
      let places = [server, Place::Channel(1), Place::Members, Place::Member(1)];
      assert!(screen.frame(FRAME, &places).into_iter().all(hidden), "{server:?}");
      screen.settle(&places);
      assert!(screen.is_still(&places));
   }
}

#[test]
fn members_that_load_later_still_come_in() {
   let mut screen = Screen::new();
   screen.settle(&[A, Place::Channel(1)]);
   let places = [A, Place::Members, Place::Member(1), Place::Member(2)];
   assert!(screen.frame(Duration::from_secs(1), &places)[1..].iter().all(|look| hidden(*look)));
   screen.settle(&places);
   assert!(screen.is_still(&[A, Place::Members, Place::Member(3)]), "scrolling");
}

#[test]
fn friends_come_in_after_a_chat() {
   let mut screen = Screen::new();
   let friends = [Place::Friends, Place::Friend(1), Place::Friend(2)];
   assert!(screen.frame(FRAME, &friends).into_iter().all(hidden));
   screen.settle(&friends);
   assert!(screen.is_still(&friends));
   screen.settle(&[Place::Visit { chat: 1, visit: 1 }]);
   assert!(screen.frame(FRAME, &friends).into_iter().all(hidden));
}

#[test]
fn a_popup_comes_in_each_time_it_opens() {
   let mut screen = Screen::new();
   for popup in [Place::Popup(7), Place::Dialog(7)] {
      for _ in 0..3 {
         assert!(screen.frame(FRAME, &[popup])[0].is_some());
         screen.settle(&[popup]);
         assert!(screen.is_still(&[popup]));
         screen.frame(FRAME, &[]);
      }
   }
}

#[test]
fn each_menu_has_its_own_rows() {
   let mut screen = Screen::new();
   let menu = |menu| [Place::MenuRow { menu, row: menu * 10 }, Place::MenuRow { menu, row: menu * 10 + 1 }];
   screen.settle(&menu(1));
   let both = [menu(1), menu(2)].concat();
   let looks = screen.frame(FRAME, &both);
   assert!(looks[0].is_none() && looks[1].is_none(), "the first menu moves again");
   assert!(hidden(looks[2]) && hidden(looks[3]), "the submenu doesn't");
   screen.settle(&both);
}

#[test]
fn settings_pages_come_in_when_you_switch() {
   let mut screen = Screen::new();
   for page in [1, 2, 1] {
      assert!(hidden(screen.frame(FRAME, &[Place::SettingsPage(page)])[0]));
      screen.settle(&[Place::SettingsPage(page)]);
      assert!(screen.is_still(&[Place::SettingsPage(page)]));
   }
}

#[test]
fn a_slow_frame_does_not_skip_the_start() {
   let mut screen = Screen::new();
   screen.frame(FRAME, &[A, Place::Channel(1)]);
   let look = screen.frame(Duration::from_millis(400), &[A, Place::Channel(1)])[1].unwrap();
   assert!(look.shift[0] < -10.0, "{look:?}");
}

#[test]
fn forgets_what_is_closed() {
   let mut screen = Screen::new();
   for id in 0..2000 {
      let places = [Place::Popup(id), Place::MenuRow { menu: id, row: 0 }, Place::Visit { chat: id, visit: id }];
      screen.frame(Duration::from_millis(34), &places);
   }
   let known = screen.stage.known();
   assert!(known < 150, "{known}");
}

#[test]
fn time_goes_on_without_the_window() {
   // Discord doesn't build the window again for a page of the settings.
   let mut screen = Screen::new();
   let page = Place::SettingsPage(1);
   let mut frames = 0;
   loop {
      screen.stage.see(page);
      // Also moves when animations are turned off in Windows, unlike `see`.
      if screen.stage.look(page).is_none() {
         break;
      }
      std::thread::sleep(Duration::from_millis(5));
      frames += 1;
      assert!(frames < 200, "it never ends");
   }
   assert!(frames > 5, "{frames}");
}

#[test]
fn rows_of_the_same_frame_have_the_same_time() {
   let mut screen = Screen::new();
   screen.stage.see(A);
   std::thread::sleep(Duration::from_millis(20));
   let looks: Vec<_> = (0..3).map(|row| screen.stage.see(Place::Channel(row))).collect();
   assert!(looks.into_iter().all(hidden));
}

#[test]
fn a_switch_only_turns_off_its_own_part() {
   let one_of_each = [
      A,
      Place::Channel(1),
      Place::Visit { chat: 1, visit: 1 },
      Place::Message { chat: 1, id: 5 },
      Place::MenuRow { menu: 1, row: 1 },
      Place::Popup(1),
      Place::SettingsPage(1),
   ];
   let moving = |wanted| {
      let mut screen = Screen::new();
      screen.stage.wanted = wanted;
      one_of_each.map(|place| screen.stage.see(place).is_some())
   };
   assert_eq!(moving(ALL), [true; 7]);
   assert_eq!(moving(Wanted { lists: false, ..ALL }), [false, false, true, true, true, true, true]);
   assert_eq!(moving(Wanted { chats: false, ..ALL }), [true, true, false, false, true, true, true]);
   assert_eq!(moving(Wanted { menus: false, ..ALL }), [true, true, true, true, false, false, true]);
   assert_eq!(moving(Wanted { pages: false, ..ALL }), [true, true, true, true, true, true, false]);
}
