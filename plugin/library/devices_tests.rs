use serde_json::Value;

use super::{
   super::{
      super::tests::lock,
      Shelf,
      last_shown,
      show_for_tests,
      stop,
      tests::{
         nobody,
         server,
         until,
      },
      worker::run,
   },
   *,
};

fn respond(request: &str) -> (u16, Value) {
   match request {
      "GET /me/player/devices" => {
         (200, json!({ "devices": [
            { "id": "1", "name": "PC", "type": "Computer", "is_active": true, "is_restricted": false },
            { "id": "2", "name": "iPhone", "type": "Smartphone", "is_active": false, "is_restricted": false },
            { "id": "3", "name": "TV", "type": "TV", "is_active": false, "is_restricted": true },
            { "id": "4", "name": "Kitchen", "type": "Speaker", "is_active": false },
         ] }))
      },
      "PUT /me/player" => (404, Value::Null),
      _ => (500, Value::Null),
   }
}

#[test]
fn moves_the_music_to_the_phone() {
   let _lock = lock();
   show_for_tests(Shelf::empty());
   player::set(None);
   open_devices(None);
   let generation = shared().generation;
   let (web, requests) = server(respond);
   let thread = std::thread::spawn(move || run(generation, web, nobody()));
   let devices = |shelf: &Shelf| shelf.devices.clone().unwrap();
   let shelf = until(|shelf| devices(shelf).list.ready().is_some());
   let list = devices(&shelf).list.ready().unwrap().clone();
   let names: Vec<_> = list.iter().map(|device| device.name.as_str()).collect();
   assert_eq!(names, ["iPhone", "Kitchen", "PC", "TV"]);
   // It plays on the PC already, and the TV can't be controlled.
   choose_device(2);
   choose_device(3);
   assert_eq!(devices(&last_shown().unwrap()).moving_to, None);
   choose_device(0);
   let shelf = until(|shelf| devices(shelf).problem.is_some());
   assert!(devices(&shelf).problem.unwrap().starts_with("It can't be reached") && !shelf.is_moved);
   let put = requests.try_iter().find(|request| request.starts_with("PUT")).unwrap();
   assert_eq!(put, r#"PUT /me/player {"device_ids":["2"],"play":false}"#);
   stop();
   thread.join().unwrap();
}

#[test]
fn plays_new_songs_where_the_music_is() {
   let _lock = lock();
   show_for_tests(Shelf::empty());
   open_devices(None);
   let generation = shared().generation;
   let (mut web, _requests) = server(|_| (204, Value::Null));
   let phone = answers::devices(&respond("GET /me/player/devices").1).remove(1);
   assert!(!is_moved());
   move_music(generation, &mut web, &mut nobody(), &phone);
   assert!(is_moved() && !is_choosing_device());
   stop();
}

#[test]
fn discord_knows_best_whether_it_plays() {
   let list = answers::devices(&respond("GET /me/player/devices").1);
   let look = |plays_here| {
      let list = sorted(list.clone(), plays_here).into_iter();
      list.filter(|device| device.is_active || device.is_discord()).map(|device| device.name).collect::<Vec<_>>()
   };
   assert_eq!(look(None), ["PC"]);
   assert_eq!(look(Some(false)), ["Discord", "PC"]);
   assert_eq!(look(Some(true)), ["Discord"]);
}
