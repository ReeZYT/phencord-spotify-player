//! The elements of Discord that we animate, and how to find them.

use std::hash::{
   DefaultHasher,
   Hash,
   Hasher as _,
};

use crate::plugins::api::{
   UiNode,
   UiTarget,
};

/// What an element is for us. The numbers say which one it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Place {
   /// Around everything else but the settings.
   Window,
   Channels { server: u64 },
   DirectMessages,
   /// A text channel, a direct message or another row at the left.
   Channel(u64),
   VoiceChannel(u64),
   Members,
   Member(u64),
   Friends,
   Friend(u64),
   /// Has a new `visit` each time that a chat is opened.
   Visit { chat: u64, visit: u64 },
   /// Around a message. Discord builds all of these before the messages in them.
   MessageRow { chat: u64, id: u64 },
   Message { chat: u64, id: u64 },
   /// The line with the date.
   Divider { chat: u64, id: u64 },
   MenuRow { menu: u64, row: u64 },
   Popup(u64),
   /// Like a popup, but Discord fades it itself.
   Dialog(u64),
   SettingsPage(u64),
}

const WINDOW: UiTarget = UiTarget::Id("workspace");
const CHANNELS: UiTarget = UiTarget::Id("channel-list-box");
const DIRECT_MESSAGES: UiTarget = UiTarget::Id("dm-list-box");
const CHANNEL: UiTarget = UiTarget::Automation("sidebar-channel");
const DIRECT_MESSAGE: UiTarget = UiTarget::Id("dm-item");
/// The rows above the direct messages, like the shop.
const TOP_ROW: UiTarget = UiTarget::Id("dm-top-item");
const MEMBERS: UiTarget = UiTarget::Id("member-list");
const MEMBER: UiTarget = UiTarget::Id("member");
const FRIENDS: UiTarget = UiTarget::Id("friends-main");
const FRIEND: UiTarget = UiTarget::Id("friend");
const VISIT: UiTarget = UiTarget::IdPrefix("chat-visit-");
const MESSAGE_ROW: UiTarget = UiTarget::Id("chat-item");
const MESSAGE: UiTarget = UiTarget::Id("msg");
const DIVIDER: UiTarget = UiTarget::Id("chat-divider");
/// The rows are called `cm3-root-copy-id` and so on, the number is another one for each
/// menu.
const MENU_ROW: UiTarget = UiTarget::AutomationPrefix("cm");
const POPUP: UiTarget = UiTarget::Id("mana_gpui::components::floating::Floating");
const DIALOG: UiTarget = UiTarget::IdPrefix("overlay-trap-");
const SETTINGS_PAGE: UiTarget = UiTarget::Id("user-settings-content");

pub(super) const TARGETS: &[UiTarget] = &[
   WINDOW,
   CHANNELS,
   DIRECT_MESSAGES,
   CHANNEL,
   DIRECT_MESSAGE,
   TOP_ROW,
   MEMBERS,
   MEMBER,
   FRIENDS,
   FRIEND,
   VISIT,
   MESSAGE_ROW,
   MESSAGE,
   DIVIDER,
   MENU_ROW,
   POPUP,
   DIALOG,
   SETTINGS_PAGE,
];

/// The element around all messages of a chat.
const CHAT: &str = "chat-rows";

pub(super) fn find(node: &UiNode<'_>) -> Option<Place> {
   let number = node.id_number();
   let chat = || node.ancestor_number(CHAT);
   Some(match node.target() {
      WINDOW => Place::Window,
      CHANNELS => Place::Channels { server: number? },
      DIRECT_MESSAGES => Place::DirectMessages,
      CHANNEL if node.id_name() == Some("ch") => Place::VoiceChannel(number?),
      CHANNEL | DIRECT_MESSAGE | TOP_ROW => Place::Channel(name_of(node)),
      MEMBERS => Place::Members,
      MEMBER => Place::Member(number?),
      FRIENDS => Place::Friends,
      FRIEND => Place::Friend(number?),
      VISIT => Place::Visit { chat: chat()?, visit: number? },
      MESSAGE_ROW => Place::MessageRow { chat: chat()?, id: number? },
      MESSAGE => Place::Message { chat: chat()?, id: number? },
      DIVIDER => Place::Divider { chat: chat()?, id: number? },
      MENU_ROW => {
         let (menu, row) = menu_row(node.automation_id()?)?;
         Place::MenuRow { menu, row }
      },
      POPUP => Place::Popup(name_of(node)),
      DIALOG => Place::Dialog(name_of(node)),
      SETTINGS_PAGE => Place::SettingsPage(hash(node.id_around()?)),
      _ => return None,
   })
}

/// `cm3-root-copy-id` is a row of the menu `cm3-root`. Submenus have another word there.
fn menu_row(name: &str) -> Option<(u64, u64)> {
   let (number, rest) = name.strip_prefix("cm")?.split_once('-')?;
   let (menu, _) = rest.split_once('-')?;
   let number: u64 = number.parse().ok()?;
   Some((hash((number, menu)), hash(name)))
}

fn name_of(node: &UiNode<'_>) -> u64 {
   hash((node.id_name(), node.id_number()))
}

fn hash(value: impl Hash) -> u64 {
   let mut hasher = DefaultHasher::new();
   value.hash(&mut hasher);
   hasher.finish()
}

#[cfg(test)]
mod tests {
   use super::menu_row;

   #[test]
   fn finds_the_menu_of_a_row() {
      let menu = |name| menu_row(name).map(|(menu, _)| menu);
      assert_eq!(menu("cm3-root-copy-id"), menu("cm3-root-leave"));
      assert_ne!(menu("cm3-root-copy-id"), menu("cm4-root-copy-id"));
      assert_ne!(menu("cm3-root-copy-id"), menu("cm3-apps-copy-id"));
      assert_ne!(menu_row("cm3-root-copy-id"), menu_row("cm3-root-leave"));
      for other in ["cm", "cmd-k-window", "cm3", "cm3-root", "composer"] {
         assert_eq!(menu_row(other), None, "{other}");
      }
   }
}
