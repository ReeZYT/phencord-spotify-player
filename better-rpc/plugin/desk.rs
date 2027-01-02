//! Everything that the window shows: all presets, the one that is open, and the live one.
//! `changes` is what you can do with them.

use std::{
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
   time::{
      Duration,
      Instant,
      SystemTime,
      UNIX_EPOCH,
   },
};

use serde_json::Value;

use super::{
   SPEC,
   activity::{
      Activity,
      Button,
      Input,
      Kind,
      is_app_id,
   },
   games::GAMES,
   medal,
   moments::{
      self,
      Change,
      Moment,
      Start,
   },
   plan::Plan,
   saved,
};
use crate::plugins::{
   api::save_plugin_store_async,
   spotify_player::text::plain,
};

/// How long a message stays there.
const NOTICE: Duration = Duration::from_secs(4);

/// Where something comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
   /// The position in `GAMES`.
   Game(usize),
   /// The id of one of your own presets.
   Own(u64),
   New,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Own {
   pub(super) id:       u64,
   pub(super) activity: Activity,
}

/// What others see right now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Live {
   pub(super) activity: Activity,
   pub(super) source:   Source,
   pub(super) start:    Start,
   /// The number of the match that somebody wants to end it after, see `plan`.
   pub(super) last:     Option<u32>,
}

pub(super) struct Desk {
   pub(super) is_open:     bool,
   /// The application that Discord gets.
   pub(super) app_id:      String,
   /// What is in the field for it. If it's empty, `app_id` is the one of CustomRPC.
   pub(super) typed_id:    String,
   /// Whether the button is above the chat.
   pub(super) above_chat:  bool,
   /// Whether Phencord's own CustomRPC is on.
   pub(super) has_old:     bool,
   pub(super) own:         Vec<Own>,
   pub(super) live:        Option<Live>,
   pub(super) opened:      Source,
   /// The preset that is open with your changes, only you see it.
   pub(super) draft:       Activity,
   /// The changes in other presets that you haven't saved.
   pub(super) edited:      Vec<(Source, Activity)>,
   /// The timer of the preview counts from here, in ms since 1970.
   pub(super) since:       u64,
   /// How far the preview is ahead, in seconds.
   pub(super) ahead:       u64,
   /// Whether the preview plays all matches again, while the live one is done with them.
   pub(super) starts_over: bool,
   /// When others see the next thing, in ms since 1970. `None` if it stays the same.
   pub(super) next_at:     Option<u64>,
   /// Whether `clock` waits for that.
   pub(super) has_clock:   bool,
   pub(super) query:       String,
   /// Where somebody types.
   pub(super) typing:      Option<Input>,
   pub(super) typed_at:    Option<Instant>,
   /// Asks whether the preset should really go.
   pub(super) is_deleting: bool,
   pub(super) notice:      Option<(&'static str, Instant)>,
}

const NO_BUTTON: Button = Button {
   text: String::new(),
   url:  String::new(),
};

static DESK: Mutex<Desk> = Mutex::new(Desk {
   is_open:     false,
   app_id:      String::new(),
   typed_id:    String::new(),
   above_chat:  false,
   has_old:     false,
   own:         Vec::new(),
   live:        None,
   opened:      Source::New,
   draft:       Activity {
      title:        String::new(),
      name:         String::new(),
      details:      String::new(),
      state:        String::new(),
      kind:         Kind::Playing,
      party:        None,
      has_timer:    true,
      large:        String::new(),
      large_text:   String::new(),
      small:        String::new(),
      small_text:   String::new(),
      buttons:      [NO_BUTTON; 2],
      change:       Change::Never,
      plan:         Plan { matches: 0, people: 0, is_off: false },
      app:          None,
      before_medal: None,
   },
   edited:      Vec::new(),
   since:       0,
   ahead:       0,
   starts_over: false,
   next_at:     None,
   has_clock:   false,
   query:       String::new(),
   typing:      None,
   typed_at:    None,
   is_deleting: false,
   notice:      None,
});

pub(super) fn desk() -> MutexGuard<'static, Desk> {
   DESK.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Desk {
   /// How the preset was before somebody changed it. `None` if it's deleted.
   pub(super) fn original(&self, source: Source) -> Option<Activity> {
      match source {
         Source::Game(index) => GAMES.get(index).map(|game| game.activity()),
         Source::Own(id) => self.own.iter().find(|own| own.id == id).map(|own| own.activity.clone()),
         Source::New => {
            Some(Activity {
               has_timer: true,
               ..Activity::default()
            })
         },
      }
   }

   pub(super) fn is_changed(&self) -> bool {
      self.original(self.opened).is_none_or(|original| original != self.draft)
   }

   /// What the preview shows, and how long its timer counts, in seconds.
   pub(super) fn shown(&self) -> (Moment, u64) {
      let (start, now) = (self.start(), now());
      let moment = moments::at(&self.draft, self.plan(), start.luck, start.reached(now));
      let time = now.saturating_sub(moment.timer_from(start)) / 1000;
      (moment, time)
   }

   /// How far the preview is, in seconds since the start.
   pub(super) fn reached(&self) -> u64 {
      self.start().reached(now())
   }

   /// When the preview has started. The timer counts from when it was activated, if that's the
   /// same preset, and so do the matches if they are still the same ones.
   pub(super) fn start(&self) -> Start {
      let mut start = Start::new(self.since);
      if let Some(live) = self.goes_on() {
         start = live.start;
      } else if let Some(live) = self.live.as_ref().filter(|live| live.source == self.opened) {
         start.since = live.start.since;
      }
      start.began = start.began.saturating_sub(self.ahead * 1000);
      start
   }

   /// The preview goes on to what comes next.
   pub(super) fn skip(&mut self) {
      if let Some(until) = self.shown().0.until {
         self.ahead += until.saturating_sub(self.reached());
      }
   }

   /// The preview starts again.
   pub(super) fn restart(&mut self) {
      self.since = now();
      self.ahead = 0;
      self.starts_over = false;
   }

   /// The application that Discord gets for it. `None` if somebody has to enter one first.
   pub(super) fn app_of(&self, activity: &Activity) -> Option<String> {
      activity.app().or_else(|| Some(&self.app_id).filter(|id| is_app_id(id)).cloned())
   }

   /// Whether it's the preset of a game. These always stay like the real game, only the tick
   /// for Medal, the mode and whether it changes by itself are up to you. You can change a copy.
   pub(super) const fn is_game(&self) -> bool {
      matches!(self.opened, Source::Game(_))
   }

   /// Whether nobody can type there.
   pub(super) fn is_locked(&self, input: Input) -> bool {
      let is_setting = matches!(input, Input::AppId | Input::Search);
      let is_mode = input == Input::Details && !self.draft.modes().is_empty() && !medal::is_on(&self.draft);
      !is_setting && (self.is_game() && !is_mode || self.draft.is_locked(input))
   }

   /// Whether the preview is exactly what others see.
   pub(super) fn is_draft_live(&self) -> bool {
      self.live.as_ref().is_some_and(|live| live.source == self.opened && live.activity.looks_like(&self.draft)) && self.ahead == 0 && !self.starts_over
   }

   /// Your presets, and then the games. Only what fits to the search.
   pub(super) fn found(&self) -> (Vec<&Own>, Vec<usize>) {
      let query = plain(self.query.trim());
      let fits = |title: &str| plain(title).contains(&query);
      let own = self.own.iter().filter(|own| fits(own.activity.shown_title())).collect();
      (own, (0..GAMES.len()).filter(|index| fits(GAMES[*index].title) || fits(GAMES[*index].name)).collect())
   }

   pub(super) fn say(&mut self, notice: &'static str) {
      self.notice = Some((notice, Instant::now()));
   }

   pub(super) fn notice(&self) -> Option<&'static str> {
      self.notice.filter(|(_, since)| since.elapsed() < NOTICE).map(|(notice, _)| notice)
   }
}

pub(crate) fn is_open() -> bool {
   desk().is_open
}

/// The preset of a game, but it always shows the same: the lobby with this many people.
pub(super) fn stay(game: &Activity, people: u32) -> Activity {
   let game = Activity {
      change: game.play().map_or(Change::Never, |(title, _)| Change::LikeGame(title)),
      ..game.clone()
   };
   let most = game.players().map_or(0, |team| team.most);
   let people = people.min(most);
   Activity {
      change: Change::Never,
      party: Some([people, most]).filter(|_| people > 0),
      plan: Plan { people, ..game.plan },
      ..moments::lobby(&game, people).activity
   }
}

/// The preset of the game with what was chosen in `last`. The names and the pictures can be
/// other ones after an update.
fn as_game(last: &Activity, index: usize) -> Activity {
   let mut last = last.clone();
   let has_medal = medal::is_on(&last);
   medal::remove(&mut last);
   let Some(mut game) = GAMES.get(index).map(|game| game.activity()) else {
      return last;
   };
   if !game.modes().is_empty() {
      game.details = last.details;
   } else if GAMES[index].play.is_some() && !matches!(last.change, Change::Steps { .. }) {
      if last.change == Change::Never {
         game = stay(&game, last.party.map_or(0, |[people, _]| people));
      }
      game.change = last.change;
   }
   game.plan = last.plan;
   if has_medal {
      medal::add(&mut game);
   }
   game
}

pub(super) fn load(json: &Value) {
   let (own, mut live) = saved::from_json(json, now());
   if let Some(live) = &mut live {
      if let Source::Game(index) = live.source {
         live.activity = as_game(&live.activity, index);
      }
   }
   let live = live.and_then(Live::after_restart);
   let mut desk = desk();
   desk.own = own;
   desk.live = live;
   desk.edited.clear();
   // What is live is the most interesting one.
   desk.opened = desk.live.as_ref().map(|live| live.source).unwrap_or(Source::Game(0));
   let live = desk.live.as_ref().map(|live| live.activity.clone());
   let original = desk.original(desk.opened);
   match live.or(original) {
      Some(draft) => desk.draft = draft,
      None => desk.opened = Source::New,
   }
}

pub(super) fn save() {
   let desk = desk();
   let json = saved::to_json(&desk.own, desk.live.as_ref());
   drop(desk);
   save_plugin_store_async(SPEC.id, json);
}

/// In ms since 1970.
pub(super) fn now() -> u64 {
   SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
}
