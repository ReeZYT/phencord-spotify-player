mod chats;
mod motion;
mod places;
mod stage;

use std::time::{
   Duration,
   Instant,
};

use super::{
   motion::{
      Feel,
      Look,
      Style,
   },
   places::Place,
   stage::{
      Stage,
      Wanted,
   },
};

const FEEL: Feel = Feel { style: Style::Smooth, pace: 1.0 };
const ALL: Wanted = Wanted { feel: FEEL, chats: true, lists: true, menus: true, pages: true };
/// 125 per second.
const FRAME: Duration = Duration::from_millis(8);

/// Discord with nothing in it, that draws what we tell it to.
struct Screen {
   stage: Stage,
   clock: Instant,
}

impl Screen {
   fn new() -> Self {
      let clock = Instant::now();
      Self { stage: Stage::new(clock, ALL), clock }
   }

   /// Draws one frame, `after` the last one.
   fn frame(&mut self, after: Duration, places: &[Place]) -> Vec<Option<Look>> {
      self.clock += after;
      self.stage.start_frame(self.clock);
      self.stage.look(Place::Window);
      for place in places {
         if let Place::Message { chat, id } = *place {
            self.stage.look(Place::MessageRow { chat, id });
         }
      }
      places.iter().map(|place| self.stage.look(*place)).collect()
   }

   /// Draws until everything is in place. Returns how long it took.
   fn settle(&mut self, places: &[Place]) -> Duration {
      let started = self.clock;
      while self.frame(FRAME, places).iter().any(Option::is_some) {
         assert!(self.clock - started < Duration::from_secs(3), "never ends: {places:?}");
      }
      self.clock - started
   }

   fn is_still(&mut self, places: &[Place]) -> bool {
      self.frame(FRAME, places).iter().all(Option::is_none)
   }
}

fn hidden(look: Option<Look>) -> bool {
   look.is_some_and(|look| look.opacity < 0.01)
}
