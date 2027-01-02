//! What you can do with the presets. Only `activate`, `publish`, `stop` and `hide` change
//! what others see.

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use super::{
   activity::{
      Activity,
      Kind,
   },
   clock,
   desk::{
      Live,
      Own,
      Source,
      desk,
      now,
      save,
      stay,
   },
   medal,
   moments::{
      self,
      Change,
      parts,
   },
   redraw,
   saved::next_id,
};

/// Opens a preset in the preview. Your changes in the last one are still there when you
/// come back.
pub(super) fn open(source: Source) {
   let mut desk = desk();
   if desk.opened == source {
      return;
   }
   let last = desk.opened;
   desk.edited.retain(|(other, _)| *other != last);
   if desk.is_changed() && desk.original(last).is_some() {
      let draft = desk.draft.clone();
      desk.edited.push((last, draft));
   }
   let edited = desk.edited.iter().find(|(other, _)| *other == source).map(|(_, draft)| draft.clone());
   if let Some(draft) = edited.or_else(|| desk.original(source)) {
      desk.opened = source;
      desk.draft = draft;
      desk.restart();
   }
}

/// An empty one. If you have started one already, the first click goes back to it.
pub(super) fn open_new() {
   if desk().opened == Source::New {
      reset();
      desk().restart();
   } else {
      open(Source::New);
   }
}

pub(super) fn set_kind(kind: Option<Kind>) {
   let mut desk = desk();
   if let Some(kind) = kind.filter(|_| !desk.is_game()) {
      desk.draft.kind = kind;
   }
}

pub(super) fn set_timer(has_timer: bool) {
   let mut desk = desk();
   if !desk.is_game() {
      desk.draft.has_timer = has_timer;
      desk.restart();
   }
}

/// Makes it look like it's recorded with Medal, or like before.
pub(super) fn set_medal(has_medal: bool) {
   let mut desk = desk();
   desk.restart();
   if !has_medal {
      medal::remove(&mut desk.draft);
   } else if desk.draft.name.trim().is_empty() {
      desk.say("It needs a name");
   } else {
      medal::add(&mut desk.draft);
   }
}

/// Whether the lines change by themselves, and how. See `Change::number`.
pub(super) fn set_change(number: u64) {
   let mut desk = desk();
   let change = Change::from_number(number, &desk.draft);
   if desk.is_game() && matches!(change, Change::Steps { .. }) {
      return;
   }
   if change != Change::Never {
      // That one always shows the same.
      medal::remove(&mut desk.draft);
   }
   let last = desk.draft.change();
   if last == change {
      return;
   }
   let people = desk.shown().0.activity.party.map_or(desk.draft.plan.people, |[people, _]| people);
   if desk.is_game() {
      // Without what has stayed there from the last time.
      let plan = desk.draft.plan;
      desk.draft = desk.original(desk.opened).unwrap_or_default();
      if change == Change::Never {
         desk.draft = stay(&desk.draft, people);
      }
      desk.draft.plan = plan;
   } else if matches!(last, Change::LikeGame(_)) && desk.draft.details.is_empty() && desk.draft.state.is_empty() {
      // Something to start with.
      let moment = moments::lobby(&desk.draft, people);
      if moment.has_picture {
         desk.draft.large = moment.activity.large;
         desk.draft.large_text = moment.activity.large_text;
      }
      desk.draft.details = moment.activity.details;
      desk.draft.state = moment.activity.state;
      desk.draft.party = desk.draft.players().map(|team| [people.min(team.most), team.most]).filter(|[people, _]| *people > 0);
   }
   desk.draft.change = change;
   desk.restart();
}

/// What somebody plays in a game like Roblox. Others see it right away if the preset is live,
/// and the timer goes on. 0 is none of them.
pub(super) fn set_mode(number: usize) {
   let mut desk = desk();
   let mode = match number.checked_sub(1).map(|index| desk.draft.modes().get(index)) {
      None => "",
      Some(Some(mode)) => mode,
      Some(None) => return,
   };
   let choose = |activity: &mut Activity| {
      // That one has its own texts.
      medal::remove(activity);
      if matches!(activity.change, Change::Steps { .. }) {
         activity.state = parts(&activity.state)[0].to_owned();
      }
      activity.change = Change::Never;
      mode.clone_into(&mut activity.details);
   };
   choose(&mut desk.draft);
   desk.ahead = 0;
   let opened = desk.opened;
   let Some(live) = desk.live.as_mut().filter(|live| live.source == opened) else {
      return;
   };
   choose(&mut live.activity);
   desk.say("Others see it now");
   drop(desk);
   publish();
   save();
}

/// Takes back all changes since the preset was saved.
pub(super) fn reset() {
   let mut desk = desk();
   if let Some(original) = desk.original(desk.opened) {
      desk.draft = original;
      desk.restart();
   }
}

/// Others see what the preview shows from now on.
pub(super) fn activate() {
   let mut desk = desk();
   if desk.app_of(&desk.draft).is_none() {
      desk.say("The application ID is missing");
      return;
   }
   if let Some((_, problem)) = desk.draft.problems().first() {
      desk.say(problem);
      return;
   }
   let mut start = desk.start();
   if desk.goes_on().is_none() {
      // Others begin with what the preview has reached, or with all of the first thing if it's
      // still there.
      let moment = desk.shown().0;
      if moment.is_over || moment.until == moments::at(&desk.draft, desk.plan(), start.luck, 0).until {
         start.began = now();
      }
      // Changes don't start the timer again, another preset does.
      if desk.live.as_ref().is_none_or(|live| live.source != desk.opened) {
         start.since = now();
      }
   }
   desk.live = Some(Live {
      activity: desk.draft.clone(),
      source: desk.opened,
      start,
      last: None,
   });
   desk.ahead = 0;
   desk.starts_over = false;
   desk.say("Others see it now");
   drop(desk);
   publish();
   save();
}

/// Sends what is live to Discord, for example after a restart, or when it has changed by itself.
pub(super) fn publish() {
   let _only = sending();
   send();
}

/// The same for `clock`, but only if it's still time for the next one.
pub(super) fn go_on() {
   let _only = sending();
   let next_at = desk().next_at;
   if next_at.is_some_and(|next_at| next_at <= now()) {
      send();
   }
}

/// Two threads can send something. The last click has to win.
fn sending() -> MutexGuard<'static, ()> {
   static SENDING: Mutex<()> = Mutex::new(());
   SENDING.lock().unwrap_or_else(PoisonError::into_inner)
}

fn send() {
   let mut desk = desk();
   let live = desk.live.as_ref().and_then(|live| Some((live, desk.app_of(&live.activity)?)));
   let (mut snapshot, mut party, mut next_at, mut ended) = (None, None, None, None);
   if let Some((live, app_id)) = live {
      let moment = live.moment();
      ended = Some(live.source).filter(|_| moment.is_over && live.plan().is_off);
      snapshot = Some(moment.activity.snapshot(&app_id, moment.timer_from(live.start)));
      party = moment.activity.shown_party();
      next_at = moment.until.map(|until| live.start.began + until * 1000);
   }
   if let Some(source) = ended {
      (snapshot, party) = (None, None);
      desk.live = None;
      if desk.opened == source {
         desk.restart();
      }
      desk.say("The last match is over, others don't see it anymore");
   }
   desk.next_at = next_at;
   clock::start(&mut desk);
   drop(desk);
   if !crate::wasm_bridge::show_better_rpc(snapshot.as_ref(), party) {
      self::desk().say("Phencord didn't take it");
   }
   if ended.is_some() {
      save();
      redraw();
   }
}

/// The plugin was turned off, but it remembers what was live.
pub(super) fn hide() {
   let _only = sending();
   desk().next_at = None;
   crate::wasm_bridge::show_better_rpc(None, None);
}

pub(super) fn stop() {
   let mut desk = desk();
   if desk.live.take().is_some_and(|live| live.source == desk.opened) {
      desk.restart();
   }
   desk.say("Others don't see it anymore");
   drop(desk);
   publish();
   save();
}

/// Saves the changes in your own preset, or makes a new one of something else.
pub(super) fn save_preset() {
   let mut desk = desk();
   let title = desk.draft.shown_title().to_owned();
   if title.is_empty() {
      desk.say("The preset needs a name");
      return;
   }
   desk.draft.title = title;
   let draft = desk.draft.clone();
   let id = if let Source::Own(id) = desk.opened { Some(id) } else { None };
   if let Some(own) = desk.own.iter_mut().find(|own| Some(own.id) == id) {
      own.activity = draft;
      desk.say("Saved");
   } else {
      let id = next_id(&desk.own);
      desk.own.push(Own { id, activity: draft });
      desk.opened = Source::Own(id);
      desk.say("Saved as your own preset");
   }
   drop(desk);
   save();
}

/// Saves what somebody else shows as your own preset, and opens it. Returns whether it's a
/// new one.
pub(super) fn keep(activity: Activity) -> bool {
   let mut desk = desk();
   // What is locked doesn't count for `looks_like`, but it comes back without `Change`.
   let is_same = |other: &Activity| other.looks_like(&activity) && other.details == activity.details && other.state == activity.state;
   let same = desk.own.iter().find(|own| is_same(&own.activity)).map(|own| own.id);
   let id = same.unwrap_or_else(|| next_id(&desk.own));
   if same.is_none() {
      desk.own.push(Own { id, activity });
   }
   drop(desk);
   open(Source::Own(id));
   if same.is_none() {
      save();
   }
   same.is_none()
}

/// Deletes your own preset with the second click. If it's live, others still see it.
pub(super) fn delete() {
   let mut desk = desk();
   let Source::Own(id) = desk.opened else {
      return;
   };
   if !desk.is_deleting {
      desk.is_deleting = true;
      return;
   }
   desk.is_deleting = false;
   desk.own.retain(|own| own.id != id);
   // It could be saved again, in case that was a mistake.
   desk.opened = Source::New;
   desk.edited.retain(|(other, _)| *other != Source::New);
   if let Some(live) = desk.live.as_mut().filter(|live| live.source == Source::Own(id)) {
      live.source = Source::New;
   }
   desk.say("The preset is deleted");
   drop(desk);
   save();
}
