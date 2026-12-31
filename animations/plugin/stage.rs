//! Knows what is shown right now, and from that what has just opened.
//!
//! Discord only builds the parts of the window again that change. So something can be there
//! even though we didn't see it for a while. Lists and pages only count as new when we saw
//! another one in the same place before.

use std::{
   collections::{
      HashMap,
      HashSet,
   },
   time::{
      Duration,
      Instant,
   },
};

use phencord_backdrop::prefers_less_motion;

use super::{
   chats::{
      Chats,
      Time,
   },
   group::Group,
   motion::{
      AROUND,
      CHANNEL,
      DIALOG,
      FRIEND,
      Feel,
      Look,
      MEMBER,
      MENU_ROW,
      PAGE,
      POPUP,
   },
   places::Place,
};

/// Building a new chat can take long. Without this, the animation would be half over
/// before you see any of it.
const MAX_FRAME: Duration = Duration::from_millis(34);
/// Menus and popups that are closed are forgotten from this many on.
const MAX_KNOWN: usize = 32;

/// The settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Wanted {
   pub(super) feel:  Feel,
   pub(super) chats: bool,
   pub(super) lists: bool,
   pub(super) menus: bool,
   pub(super) pages: bool,
}

/// What the left side shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sidebar {
   Server(u64),
   DirectMessages,
}

#[derive(Debug)]
struct Popup {
   group:       Group,
   last_window: u64,
}

#[derive(Debug)]
pub(super) struct Stage {
   pub(super) wanted: Wanted,
   /// What we saw in this frame. The next one starts when something comes again.
   seen:              HashSet<Place>,
   /// Counts them.
   frame:             u64,
   frame_started:     Instant,
   /// Like a clock that waits for slow frames, see [`MAX_FRAME`].
   now:               Duration,
   prefers_less:      bool,
   /// Counts how often [`Place::Window`] was built.
   windows:           u64,
   sidebar:           Option<Sidebar>,
   channels:          Group,
   /// Discord builds them after the text channels, even if they are above those.
   voice_channels:    Group,
   /// `None` until those of a new server are there.
   members:           Option<Group>,
   /// `None` while something else is shown.
   friends:           Option<Group>,
   chats:             Chats,
   menus:             HashMap<u64, Group>,
   popups:            HashMap<u64, Popup>,
   page:              Option<(u64, Group)>,
}

impl Stage {
   pub(super) fn new(started: Instant, wanted: Wanted) -> Self {
      Self {
         wanted,
         seen: HashSet::new(),
         frame: 0,
         frame_started: started,
         now: Duration::ZERO,
         prefers_less: false,
         windows: 0,
         sidebar: None,
         channels: Group::new(Duration::ZERO),
         voice_channels: Group::new(Duration::ZERO),
         members: None,
         friends: None,
         chats: Chats::default(),
         menus: HashMap::new(),
         popups: HashMap::new(),
         page: None,
      }
   }

   /// Called for each element right before Discord draws it. Returns how it has to look
   /// now, `None` is as always.
   pub(super) fn see(&mut self, place: Place) -> Option<Look> {
      if self.is_next_frame(place) {
         self.start_frame(Instant::now());
         self.prefers_less = prefers_less_motion();
      }
      let is_wanted = !self.prefers_less && self.is_wanted(place);
      // Also without animations, or everything would move after turning them on.
      self.look(place).filter(|_| is_wanted)
   }

   fn is_next_frame(&mut self, place: Place) -> bool {
      // This one is in every message.
      if matches!(place, Place::Visit { .. }) || self.seen.insert(place) {
         return false;
      }
      self.seen.clear();
      self.seen.insert(place);
      true
   }

   pub(super) fn start_frame(&mut self, started: Instant) {
      self.frame += 1;
      self.now += started.saturating_duration_since(self.frame_started).min(MAX_FRAME);
      self.frame_started = started;
   }

   fn is_wanted(&self, place: Place) -> bool {
      match place {
         Place::Window | Place::MessageRow { .. } => false,
         Place::Visit { .. } | Place::Message { .. } | Place::Divider { .. } => self.wanted.chats,
         Place::MenuRow { .. } | Place::Popup(_) | Place::Dialog(_) => self.wanted.menus,
         Place::SettingsPage(_) => self.wanted.pages,
         _ => self.wanted.lists,
      }
   }

   pub(super) fn look(&mut self, place: Place) -> Option<Look> {
      let (now, feel) = (self.now, self.wanted.feel);
      let time = Time { smooth: now, real: self.frame_started, frame: self.frame };
      match place {
         Place::Window => {
            self.windows += 1;
            None
         },
         Place::Channels { server } => self.switch_sidebar(Sidebar::Server(server)),
         Place::DirectMessages => self.switch_sidebar(Sidebar::DirectMessages),
         Place::Channel(row) => self.channels.row(row, now, CHANNEL, feel),
         Place::VoiceChannel(row) => self.voice_channels.row(row, now, CHANNEL, feel),
         Place::Members => self.members.get_or_insert_with(|| Group::new(now)).whole(now, AROUND, feel),
         Place::Member(row) => self.members.as_mut()?.row(row, now, MEMBER, feel),
         Place::Friends => {
            self.chats.leave();
            self.friends.get_or_insert_with(|| Group::new(now)).whole(now, AROUND, feel)
         },
         Place::Friend(row) => self.friends.as_mut()?.row(row, now, FRIEND, feel),
         Place::Visit { chat, visit } => {
            self.friends = None;
            self.chats.visit(chat, visit, time, feel)
         },
         Place::MessageRow { chat, id } => {
            self.chats.row(chat, id, time);
            None
         },
         Place::Message { chat, id } => self.chats.message(chat, id, time, feel),
         Place::Divider { chat, .. } => self.chats.divider(chat, time, feel),
         Place::MenuRow { menu, row } => {
            if self.menus.len() > MAX_KNOWN {
               self.menus.retain(|_, group| group.age(now) < Duration::from_secs(1));
            }
            self.menus.entry(menu).or_insert_with(|| Group::new(now)).row(row, now, MENU_ROW, feel)
         },
         Place::Popup(id) => self.popup(id).whole(now, POPUP, feel),
         Place::Dialog(id) => self.popup(id).whole(now, DIALOG, feel),
         Place::SettingsPage(id) => {
            if self.page.as_ref().is_none_or(|(shown, _)| *shown != id) {
               self.page = Some((id, Group::new(now)));
            }
            self.page.as_ref()?.1.whole(now, PAGE, feel)
         },
      }
   }

   fn switch_sidebar(&mut self, shown: Sidebar) -> Option<Look> {
      if self.sidebar.replace(shown) != Some(shown) {
         self.channels = Group::new(self.now);
         self.voice_channels = Group::new(self.now);
         self.members = None;
      }
      self.channels.whole(self.now, AROUND, self.wanted.feel)
   }

   /// Discord always builds popups together with the window, so it was closed if it was
   /// missing once.
   fn popup(&mut self, id: u64) -> &Group {
      let (now, windows) = (self.now, self.windows);
      if self.popups.len() > MAX_KNOWN {
         self.popups.retain(|_, popup| popup.last_window + 1 >= windows);
      }
      let popup = self.popups.entry(id).or_insert_with(|| Popup { group: Group::new(now), last_window: windows });
      if popup.last_window + 1 < windows {
         popup.group = Group::new(now);
      }
      popup.last_window = windows;
      &popup.group
   }

   /// How much it remembers.
   #[cfg(test)]
   pub(super) fn known(&self) -> usize {
      self.menus.len() + self.popups.len() + self.chats.known()
   }
}
