//! Messages: all of them when you open a chat, later only new ones.

use std::{
   collections::{
      HashMap,
      HashSet,
   },
   time::{
      Duration,
      Instant,
      SystemTime,
      UNIX_EPOCH,
   },
};

use super::{
   group::{
      Group,
      wait_of,
   },
   motion::{
      AROUND,
      Feel,
      Look,
      MESSAGE,
      NEW_MESSAGE,
   },
};

/// More chats than anybody has open at once, older ones are forgotten.
const MAX_CHATS: usize = 16;
/// Until then a chat is still loading, and its messages aren't new.
const LOADED_AFTER: Duration = Duration::from_millis(500);
/// How long sending a message may take, see [`Chat::take_replaced`].
const SENT_WITHIN: Duration = Duration::from_secs(10);
/// Older messages only appear because you scroll down to them.
const NEW_FOR: Duration = Duration::from_secs(120);
const CLOCK_ERROR: Duration = Duration::from_secs(60);
/// Discord counts from the first second of 2015.
const DISCORD_EPOCH_MS: u64 = 1_420_070_400_000;
/// The part of an id that says when it was made comes after these bits.
const TIME_SHIFT: u32 = 22;

/// When a frame is drawn.
#[derive(Clone, Copy, Debug)]
pub(super) struct Time {
   /// For what moves, this one waits for slow frames.
   pub(super) smooth: Duration,
   pub(super) real:   Instant,
   pub(super) frame:  u64,
}

#[derive(Debug)]
struct Chat {
   visit:  u64,
   /// The messages that were there when it was opened, `None` if it was open already.
   opened: Option<Group>,
   since:  Instant,
   newest: u64,
   /// Messages that came in later.
   added:  HashMap<u64, Added>,
   /// Which messages are drawn in this frame, and which were in the one before.
   frame:  u64,
   drawn:  HashSet<u64>,
   before: HashSet<u64>,
}

#[derive(Clone, Copy, Debug)]
struct Added {
   since:       Time,
   is_replaced: bool,
}

#[derive(Debug, Default)]
pub(super) struct Chats {
   chats:      HashMap<u64, Chat>,
   /// The one that you saw last. `None` after you were somewhere else.
   last_shown: Option<u64>,
}

impl Chats {
   /// Something else is shown instead of a chat.
   pub(super) fn leave(&mut self) {
      self.last_shown = None;
   }

   /// Every message tells us which visit it belongs to. The first one of a new visit has
   /// only its inside left to hide, the messages after it are hidden completely.
   pub(super) fn visit(&mut self, chat: u64, visit: u64, now: Time, feel: Feel) -> Option<Look> {
      let is_other_chat = self.last_shown.replace(chat) != Some(chat);
      if self.chats.get(&chat).is_some_and(|known| known.visit == visit) {
         return None;
      }
      if self.chats.len() >= MAX_CHATS {
         let oldest = self.chats.iter().min_by_key(|(_, chat)| chat.since).map(|(id, _)| *id);
         oldest.map(|id| self.chats.remove(&id));
      }
      let opened = is_other_chat.then(|| Group::new(now.smooth));
      let look = opened.as_ref().and_then(|group| group.whole(now.smooth, MESSAGE, feel));
      self.chats.insert(chat, Chat {
         visit,
         opened,
         since: now.real,
         newest: 0,
         added: HashMap::new(),
         frame: now.frame,
         drawn: HashSet::new(),
         before: HashSet::new(),
      });
      look
   }

   pub(super) fn row(&mut self, chat: u64, id: u64, now: Time) {
      let Some(chat) = self.chats.get_mut(&chat) else {
         return;
      };
      if chat.frame != now.frame {
         chat.frame = now.frame;
         chat.before = std::mem::take(&mut chat.drawn);
      }
      chat.drawn.insert(id);
   }

   pub(super) fn message(&mut self, chat: u64, id: u64, now: Time, feel: Feel) -> Option<Look> {
      let chat = self.chats.get_mut(&chat)?;
      if let Some(since) = chat.new_since(id, now) {
         chat.added.insert(id, Added { since, is_replaced: false });
      }
      if age_of(id).is_some() {
         chat.newest = chat.newest.max(id);
      }
      if let Some(added) = chat.added.get(&id) {
         let elapsed = now.smooth.saturating_sub(added.since.smooth);
         return NEW_MESSAGE.after(elapsed, Duration::ZERO, feel);
      }
      let group = chat.opened.as_mut()?;
      group.add(id, now.smooth, MESSAGE, feel)?;
      // From the bottom to the top, that's where you look first.
      MESSAGE.after(group.age(now.smooth), wait_of(group.newer_than(id)), feel)
   }

   #[cfg(test)]
   pub(super) fn known(&self) -> usize {
      self.chats.len()
   }

   pub(super) fn divider(&self, chat: u64, now: Time, feel: Feel) -> Option<Look> {
      self.chats.get(&chat)?.opened.as_ref()?.whole(now.smooth, AROUND, feel)
   }
}

impl Chat {
   /// Since when a message is there that wasn't before, `None` if it's an old one.
   fn new_since(&mut self, id: u64, now: Time) -> Option<Time> {
      let is_loaded = now.real.saturating_duration_since(self.since) > LOADED_AFTER;
      let is_known = self.added.contains_key(&id) || self.before.contains(&id);
      let age = age_of(id);
      if self.newest == 0 || !is_loaded || is_known || age.is_some_and(|age| age > NEW_FOR) {
         return None;
      }
      self.take_replaced(now).or((age.is_none() || id > self.newest).then_some(now))
   }

   /// Your own message is shown right away and gets another id once Discord has sent it.
   /// That must not look like one more message, so it goes on where the first one was,
   /// which is gone now.
   fn take_replaced(&mut self, now: Time) -> Option<Time> {
      self.added.retain(|_, added| {
         now.real.saturating_duration_since(added.since.real) < SENT_WITHIN
      });
      let (_, gone) = self
         .added
         .iter_mut()
         .filter(|(id, added)| {
            !added.is_replaced && self.before.contains(id) && !self.drawn.contains(id)
         })
         .max_by_key(|(id, _)| **id)?;
      gone.is_replaced = true;
      Some(gone.since)
   }
}

/// How long ago a message was made, from its id. `None` if that can't be, so it's not a
/// real id: Discord only knows that of your own message once it's sent.
fn age_of(id: u64) -> Option<Duration> {
   let made = id >> TIME_SHIFT;
   if made == 0 {
      return None;
   }
   let made = UNIX_EPOCH + Duration::from_millis(made + DISCORD_EPOCH_MS);
   // The clock of this computer can be a bit slow.
   (SystemTime::now() + CLOCK_ERROR).duration_since(made).ok()
}
