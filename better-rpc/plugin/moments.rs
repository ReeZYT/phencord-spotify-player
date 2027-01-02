//! What others see at one moment, if the preset changes by itself. Everything comes from a
//! start and the time since then, so the preview and the live one do the same, and nothing
//! has to be remembered.

use super::{
   activity::{
      Activity,
      Input,
   },
   games,
   matches::{
      Basis,
      Play,
   },
   medal,
   plan::Plan,
};

/// Whether the lines of a preset change by themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Change {
   #[default]
   Never,
   /// Like in the game with this title, see `matches`.
   LikeGame(&'static str),
   /// One after the other of what is between the `|` in both lines.
   Steps { is_random: bool, pace: Pace },
}

impl Change {
   /// For the click on it.
   pub(super) fn number(self) -> u64 {
      match self {
         Self::Never => 0,
         Self::LikeGame(_) => 1,
         Self::Steps { is_random, pace } => STEPS + pace.number() as u64 + if is_random { RANDOM } else { 0 },
      }
   }

   pub(super) fn from_number(number: u64, activity: &Activity) -> Self {
      match number.checked_sub(STEPS) {
         Some(number) => {
            Self::Steps {
               is_random: number >= RANDOM,
               pace:      Pace::ALL[(number % RANDOM) as usize],
            }
         },
         None => activity.play().filter(|_| number == 1).map_or(Self::Never, |(title, _)| Self::LikeGame(title)),
      }
   }
}

const STEPS: u64 = 2;
const RANDOM: u64 = Pace::ALL.len() as u64;

/// How long a step takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Pace {
   Quick,
   #[default]
   Normal,
   Slow,
   Long,
}

impl Pace {
   pub(super) const ALL: [Self; 4] = [Self::Quick, Self::Normal, Self::Slow, Self::Long];

   /// In minutes.
   pub(super) const fn minutes(self) -> [u64; 2] {
      match self {
         Self::Quick => [1, 3],
         Self::Normal => [5, 10],
         Self::Slow => [15, 30],
         Self::Long => [30, 60],
      }
   }

   pub(super) const fn name(self) -> &'static str {
      match self {
         Self::Quick => "1–3 min",
         Self::Normal => "5–10 min",
         Self::Slow => "15–30 min",
         Self::Long => "30–60 min",
      }
   }

   pub(super) fn number(self) -> usize {
      Self::ALL.iter().position(|pace| *pace == self).unwrap_or(0)
   }
}

/// When something was activated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Start {
   /// The timer counts from here, in ms since 1970.
   pub(super) since: u64,
   /// The first match has begun here. That's earlier if somebody has gone on in the preview, and
   /// later if there are other matches now.
   pub(super) began: u64,
   /// What comes depends on this.
   pub(super) luck:  u64,
}

impl Start {
   pub(super) const fn new(now: u64) -> Self {
      Self { since: now, began: now, luck: now }
   }

   /// How far it is, in seconds.
   pub(super) const fn reached(self, now: u64) -> u64 {
      now.saturating_sub(self.began) / 1000
   }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Moment {
   pub(super) activity:    Activity,
   /// The timer counts from here, in seconds since the start. 0 is when it was activated.
   pub(super) from:        u64,
   /// When the next one begins. `None` if it stays like this.
   pub(super) until:       Option<u64>,
   /// Whether the picture changes as well.
   pub(super) has_picture: bool,
   /// Which match it is, or the last one. 0 if it has none.
   pub(super) number:      u32,
   /// Whether all matches of the plan are over.
   pub(super) is_over:     bool,
}

impl Moment {
   /// Where the timer really counts from, in ms since 1970. A match has its own one, because the
   /// score has to fit to the time.
   pub(super) const fn timer_from(&self, start: Start) -> u64 {
      if self.from == 0 { start.since } else { start.began + self.from * 1000 }
   }
}

/// What `activity` shows `now` seconds after `start`, which also decides what comes.
pub(super) fn at(activity: &Activity, plan: Plan, start: u64, now: u64) -> Moment {
   play(activity, plan, start, now, false)
}

/// What can stay like this for hours, and not the middle of a match. It's only the name of the
/// game if the real one doesn't show more.
pub(super) fn lobby(activity: &Activity, people: u32) -> Moment {
   let plan = Plan { people, ..Plan::default() };
   let shows_more = activity.play().is_some_and(|(_, play)| play.basis != Basis::OnlyName);
   let quiet = Activity { change: Change::Never, ..activity.clone() };
   play(if shows_more { activity } else { &quiet }, plan, 0, 0, true)
}

fn play(activity: &Activity, plan: Plan, start: u64, now: u64, is_lobby: bool) -> Moment {
   let mut moment = Moment {
      activity:    activity.clone(),
      from:        0,
      until:       None,
      has_picture: false,
      number:      0,
      is_over:     false,
   };
   let shown = match activity.change() {
      Change::Never => return moment,
      Change::Steps { is_random, pace } => steps(activity, is_random, pace, start, now),
      Change::LikeGame(title) => {
         let Some((game, play)) = games::find(title).and_then(|game| Some((game, game.play?))) else {
            return moment;
         };
         let mut stage = Stage::new(play, plan, start, now);
         let mut number = 0;
         while stage.shown.is_none() {
            stage.is_over = is_lobby || plan.matches > 0 && number == plan.matches;
            number += u32::from(!stage.is_over);
            (play.script)(&mut stage);
         }
         moment.is_over = stage.is_over;
         moment.number = if play.team.is_some() { number } else { 0 };
         let mut shown = stage.shown.unwrap_or_default();
         if activity.app.is_some() {
            // The picture of somebody else can be from another match.
            shown.picture = shown.picture.or_else(|| Some((game.picture(), String::new())));
         }
         shown
      },
   };
   moment.activity.details = shown.details;
   moment.activity.state = shown.state;
   if matches!(activity.change(), Change::LikeGame(_)) {
      moment.activity.party = shown.party;
   }
   if let Some((url, text)) = shown.picture {
      moment.activity.large = url;
      moment.activity.large_text = text;
      moment.has_picture = true;
   }
   moment.from = shown.from;
   moment.until = shown.until;
   moment
}

/// When the last match is over, in seconds after `start`. `None` if there's always another one.
pub(super) fn end(activity: &Activity, plan: Plan, start: u64) -> Option<u64> {
   let Change::LikeGame(title) = activity.change() else {
      return None;
   };
   let play = games::find(title)?.play.filter(|_| plan.matches > 0)?;
   let mut stage = Stage::new(play, plan, start, u64::MAX);
   for _ in 0..plan.matches {
      (play.script)(&mut stage);
   }
   Some(stage.now)
}

#[derive(Clone, Debug, Default)]
pub(super) struct Shown {
   details: String,
   state:   String,
   party:   Option<[u32; 2]>,
   picture: Option<(String, String)>,
   from:    u64,
   /// `None` if nothing comes after it.
   until:   Option<u64>,
}

/// Where the games of `matches` play. A script shows one thing after the other until it has
/// reached the time that somebody wants to know, and starts over if it ends before that.
pub(super) struct Stage {
   luck:    Luck,
   /// The same for everything since the start.
   start:   u64,
   now:     u64,
   wanted:  u64,
   from:    u64,
   party:   Option<[u32; 2]>,
   picture: Option<(String, String)>,
   shown:   Option<Shown>,
   /// How many people somebody wants, 0 if that's up to the script.
   people:  u32,
   /// All matches were played. The first thing that the script shows stays then.
   is_over: bool,
}

impl Stage {
   fn new(play: Play, plan: Plan, start: u64, wanted: u64) -> Self {
      let most = play.team.map_or(0, |team| team.most);
      let people = plan.people.min(most);
      Self {
         luck: Luck(start),
         start,
         now: 0,
         wanted,
         from: 0,
         party: Some([people, most]).filter(|_| people > 0),
         picture: None,
         shown: None,
         people,
         is_over: false,
      }
   }

   /// Shows both lines for some seconds.
   pub(super) fn show(&mut self, details: &str, state: &str, [least, most]: [u64; 2]) {
      if !self.is_over {
         self.now += self.luck.between(least.max(1), most.max(1));
      }
      if self.shown.is_none() && (self.is_over || self.now > self.wanted) {
         self.shown = Some(Shown {
            details: details.to_owned(),
            state:   state.to_owned(),
            party:   self.party,
            picture: self.picture.clone(),
            from:    self.from,
            until:   Some(self.now).filter(|_| !self.is_over),
         });
      }
   }

   /// The timer starts again with what comes next.
   pub(super) fn restart_timer(&mut self) {
      self.from = self.now;
   }

   /// The timer counts from the start of the game, not from the one of the match.
   pub(super) fn show_whole_time(&mut self) {
      self.from = 0;
   }

   /// In seconds since the start.
   pub(super) const fn now(&self) -> u64 {
      self.now
   }

   /// Whether nobody wants to play another match.
   pub(super) const fn is_over(&self) -> bool {
      self.is_over
   }

   /// How many people somebody wants to play with. `None` if that's up to the script.
   pub(super) fn people(&self) -> Option<u32> {
      Some(self.people).filter(|people| *people > 0)
   }

   /// How many play together, and how many could.
   pub(super) fn set_party(&mut self, party: Option<[u32; 2]>) {
      self.party = party;
   }

   pub(super) fn set_picture(&mut self, url: String, text: &str) {
      self.picture = Some((url, text.to_owned()));
   }

   pub(super) fn between(&mut self, least: u64, most: u64) -> u64 {
      self.luck.between(least, most)
   }

   /// Whether something happens that does so in this many of 100 times.
   pub(super) fn happens(&mut self, percent: u64) -> bool {
      self.luck.between(1, 100) <= percent
   }

   pub(super) fn any<T: Copy>(&mut self, all: &[T]) -> T {
      all[self.luck.between(0, all.len() as u64 - 1) as usize]
   }

   /// The same one every time, somebody doesn't play another mode in every match.
   /// `what` keeps different questions apart.
   pub(super) fn usual<T: Copy>(&self, what: u64, all: &[T]) -> T {
      all[Luck(self.start ^ what.wrapping_mul(0x9E37_79B9)).between(0, all.len() as u64 - 1) as usize]
   }
}

/// Numbers that look random, but are the same for the same start (`SplitMix64`).
struct Luck(u64);

impl Luck {
   fn next(&mut self) -> u64 {
      self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
      let mut number = self.0;
      number = (number ^ (number >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
      number = (number ^ (number >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
      number ^ (number >> 31)
   }

   fn between(&mut self, least: u64, most: u64) -> u64 {
      let (least, most) = (least.min(most), least.max(most));
      least + self.next() % (most - least + 1)
   }
}

/// The steps in a line.
pub(super) fn parts(line: &str) -> Vec<&str> {
   line.split('|').map(str::trim).collect()
}

fn steps(activity: &Activity, is_random: bool, pace: Pace, start: u64, now: u64) -> Shown {
   let (details, states) = (parts(&activity.details), parts(&activity.state));
   let mut luck = Luck(start);
   let [least, most] = pace.minutes().map(|minutes| minutes * 60);
   let (mut until, mut step) = (0, 0);
   let mut last = [0, 0];
   loop {
      let chosen = [details.len(), states.len()].map(|count| {
         if is_random { luck.between(0, count as u64 - 1) as usize } else { step % count }
      });
      // The same one twice in a row would look like nothing has happened.
      let is_again = is_random && step > 0 && chosen == last && details.len().max(states.len()) > 1;
      let [detail, state] = if is_again { [(chosen[0] + 1) % details.len(), (chosen[1] + 1) % states.len()] } else { chosen };
      last = [detail, state];
      until += luck.between(least, most);
      let texts = [details[detail], states[state]].map(|text| with_numbers(text, &mut luck));
      if until > now {
         let [details, state] = texts;
         return Shown {
            details,
            state,
            until: Some(until),
            ..Shown::default()
         };
      }
      step += 1;
   }
}

/// Puts a number into every `{1-20}`.
fn with_numbers(text: &str, luck: &mut Luck) -> String {
   let mut done = String::new();
   let mut rest = text;
   while let Some((before, after)) = rest.split_once('{') {
      done.push_str(before);
      let range = after.split_once('}').and_then(|(range, after)| {
         let (least, most) = range.split_once('-')?;
         Some((least.trim().parse().ok()?, most.trim().parse().ok()?, after))
      });
      if let Some((least, most, after)) = range {
         done.push_str(&luck.between(least, most).to_string());
         rest = after;
      } else {
         done.push('{');
         rest = after;
      }
   }
   done + rest
}

impl Activity {
   /// Medal always shows the same.
   pub(super) fn change(&self) -> Change {
      if medal::is_on(self) { Change::Never } else { self.change }
   }

   /// The game that it can change like.
   pub(super) fn play(&self) -> Option<(&'static str, Play)> {
      let game = match self.change {
         Change::LikeGame(title) => games::find(title),
         _ => games::named(medal::name_of_game(self)),
      };
      game.and_then(|game| Some((game.title, game.play?)))
   }

   /// Whether nobody can type there, because it changes by itself.
   pub(super) fn is_locked(&self, input: Input) -> bool {
      if !matches!(self.change(), Change::LikeGame(_)) {
         return false;
      }
      match input {
         Input::Details | Input::State => true,
         Input::Large | Input::LargeText => at(self, Plan::default(), 0, 0).has_picture,
         _ => false,
      }
   }
}
