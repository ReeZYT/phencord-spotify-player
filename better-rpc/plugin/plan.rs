//! How long somebody plays: how many matches, with how many people, and what comes after that.
//! Without a plan the matches go on until you turn it off.

use serde_json::{
   Value,
   json,
};

use super::{
   changes::publish,
   desk::{
      Desk,
      Live,
      desk,
      now,
      save,
      stay,
   },
   moments::{
      self,
      Change,
      Moment,
   },
};

/// Nobody plays more in one go.
const MOST_MATCHES: u32 = 50;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Plan {
   /// 0 if there is no end.
   pub(super) matches: u32,
   /// Together with you. 0 leaves it to the game.
   pub(super) people:  u32,
   /// Whether others don't see it anymore after the last match. You stay in the lobby otherwise.
   pub(super) is_off:  bool,
}

impl Plan {
   pub(super) fn to_json(self) -> Value {
      json!({ "matches": self.matches, "people": self.people, "off": self.is_off })
   }

   pub(super) fn from_json(json: &Value) -> Self {
      let number = |name: &str| json[name].as_u64().and_then(|number| u32::try_from(number).ok()).unwrap_or(0);
      Self {
         matches: number("matches").min(MOST_MATCHES),
         people:  number("people"),
         is_off:  json["off"] == true,
      }
   }
}

/// Changes the plan of the preset that is open. The preview shows it from the start, or from
/// where the live one is.
fn change(change: impl FnOnce(&mut Plan)) {
   let mut desk = desk();
   if desk.draft.team().is_some() {
      change(&mut desk.draft.plan);
      desk.restart();
   }
}

pub(super) fn set_matches(matches: u64) {
   change(|plan| plan.matches = matches.min(u64::from(MOST_MATCHES)) as u32);
}

pub(super) fn set_people(people: u64) {
   let people = u32::try_from(people).unwrap_or(0);
   change(|plan| plan.people = people);
   let mut desk = desk();
   if let Some(team) = desk.draft.players().filter(|_| desk.draft.team().is_none()) {
      // It always shows the same ones then. They are still there if it changes by itself again.
      if desk.is_game() {
         desk.draft = stay(&desk.draft, people);
      } else {
         let people = people.min(team.most);
         desk.draft.plan.people = people;
         desk.draft.party = Some([people, team.most]).filter(|_| people > 0);
      }
   }
}

pub(super) fn set_off(is_off: bool) {
   change(|plan| plan.is_off = is_off);
}

/// The preview begins with the first match again. If others have seen all of them, `activate`
/// plays them once more.
pub(super) fn again() {
   let mut desk = desk();
   let opened = desk.opened;
   let is_done = desk.live.as_ref().is_some_and(|live| live.source == opened && live.moment().is_over);
   desk.restart();
   desk.starts_over = is_done;
}

/// Others don't see it anymore after the match that is going on. The second click takes that
/// back.
pub(super) fn end_after_match() {
   let mut desk = desk();
   let Some(live) = &mut desk.live else {
      return;
   };
   if live.last.take().is_none() {
      let moment = live.moment();
      live.last = Some(moment.number).filter(|number| *number > 0 && !moment.is_over);
   }
   drop(desk);
   publish();
   save();
}

impl Live {
   /// How far it is, in seconds since the start.
   pub(super) fn reached(&self) -> u64 {
      self.start.reached(now())
   }

   /// The plan that counts, `last` is more important than what the preset says.
   pub(super) fn plan(&self) -> Plan {
      let plan = self.activity.shown_plan();
      self.last.map_or(plan, |matches| Plan { matches, is_off: true, ..plan })
   }

   /// What others see right now.
   pub(super) fn moment(&self) -> Moment {
      moments::at(&self.activity, self.plan(), self.start.luck, self.reached())
   }

   /// In how many seconds the last match is over. `None` if there's always another one.
   pub(super) fn left(&self) -> Option<u64> {
      moments::end(&self.activity, self.plan(), self.start.luck).map(|end| end.saturating_sub(self.reached()))
   }

   /// Discord was closed in between. `None` if the last match has ended, and nothing comes after
   /// it.
   pub(super) fn after_restart(mut self) -> Option<Self> {
      if self.moment().is_over {
         if self.plan().is_off {
            return None;
         }
         // Nobody sits in the lobby for the whole night.
         let end = moments::end(&self.activity, self.plan(), self.start.luck)?;
         self.start.since = now();
         self.start.began = now().saturating_sub(end * 1000);
      }
      Some(self)
   }
}

impl Desk {
   /// The live one, if the preview goes on with it. Other matches begin in the lobby, and not
   /// somewhere in between: nobody can join in the middle of one.
   pub(super) fn goes_on(&self) -> Option<&Live> {
      let live = self.live.as_ref().filter(|live| live.source == self.opened && !self.starts_over)?;
      let (change, plan) = (self.draft.change(), self.draft.shown_plan());
      if matches!(change, Change::LikeGame(_)) {
         let is_same = live.activity.change() == change && live.plan().people == plan.people;
         let has_more = || live.moment().is_over && !moments::at(&self.draft, plan, live.start.luck, live.reached()).is_over;
         if !is_same || has_more() {
            return None;
         }
      }
      Some(live)
   }

   /// The plan of what the preview shows.
   pub(super) fn plan(&self) -> Plan {
      let is_same = |live: &&Live| live.activity.looks_like(&self.draft);
      self.goes_on().filter(is_same).map_or_else(|| self.draft.shown_plan(), Live::plan)
   }

   /// In how many seconds the last match of the preview is over.
   pub(super) fn left(&self) -> Option<u64> {
      moments::end(&self.draft, self.plan(), self.start().luck).map(|end| end.saturating_sub(self.reached()))
   }
}
