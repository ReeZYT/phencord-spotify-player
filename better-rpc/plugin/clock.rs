//! Waits until what others see has to change, and sends it then.

use std::time::Duration;

use super::{
   changes::go_on,
   desk::{
      Desk,
      desk,
   },
};

/// How often it looks. The time can jump when the computer wakes up, so it never sleeps long.
const LOOK: Duration = Duration::from_secs(2);

/// Starts it if there is something to wait for. It ends by itself.
pub(super) fn start(desk: &mut Desk) {
   if cfg!(test) || desk.has_clock || desk.next_at.is_none() {
      return;
   }
   let thread = std::thread::Builder::new().name("phencord-rpc-clock".to_owned()).spawn(run);
   match thread {
      Ok(_) => desk.has_clock = true,
      Err(e) => log::warn!("better rpc: nothing changes by itself: {e}"),
   }
}

fn run() {
   loop {
      std::thread::sleep(LOOK);
      let mut desk = desk();
      if desk.next_at.is_none() {
         desk.has_clock = false;
         return;
      }
      drop(desk);
      go_on();
   }
}
