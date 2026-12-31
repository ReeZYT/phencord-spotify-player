//! With elements as Discord has them.

use super::super::{
   SPEC,
   places::{
      Place,
      TARGETS,
      find,
   },
};
use crate::{
   plugins::api::UiTarget,
   ui_tap::{
      TestNodeSpec,
      TestPathEntry,
      with_test_ui_node,
   },
};

const MESSAGE: u64 = 1_400_000_000_000_000_123;

fn place(name: &str, number: Option<u64>, around: &[TestPathEntry<'_>]) -> Option<Place> {
   let target = *TARGETS
      .iter()
      .find(|target| match target {
         UiTarget::Id(id) => *id == name,
         UiTarget::IdPrefix(prefix) => name.starts_with(prefix),
         _ => false,
      })
      .unwrap_or_else(|| panic!("nobody asks for {name}"));
   let spec = TestNodeSpec {
      target,
      id_name: Some(name),
      id_number: number,
      label: None,
      background_rgb: None,
      own_path: &[],
      around_path: around,
      child_count: 1,
   };
   let mut found = None;
   with_test_ui_node(&spec, |node| found = find(node));
   found
}

#[test]
fn finds_messages_and_their_chat() {
   let around = [TestPathEntry::NamedInt("chat-rows", 5), TestPathEntry::NamedInt("chat-item", MESSAGE)];
   assert_eq!(place("msg", Some(MESSAGE), &around), Some(Place::Message { chat: 5, id: MESSAGE }));
   let row = place("chat-item", Some(MESSAGE), &around[..1]);
   assert_eq!(row, Some(Place::MessageRow { chat: 5, id: MESSAGE }));
   assert_eq!(place("chat-visit-{}", Some(2), &around), Some(Place::Visit { chat: 5, visit: 2 }));
   assert_eq!(place("chat-divider", Some(1), &around), Some(Place::Divider { chat: 5, id: 1 }));
   assert_eq!(place("msg", Some(MESSAGE), &[]), None, "in the search it's no chat");
}

#[test]
fn finds_lists() {
   assert_eq!(place("workspace", None, &[]), Some(Place::Window));
   assert_eq!(place("channel-list-box", Some(4), &[]), Some(Place::Channels { server: 4 }));
   assert_eq!(place("member", Some(9), &[]), Some(Place::Member(9)));
   assert_eq!(place("friend", Some(9), &[]), Some(Place::Friend(9)));
   assert_ne!(place("dm-item", Some(1), &[]), place("dm-top-item", Some(1), &[]));
}

#[test]
fn settings_pages_have_the_name_around_them() {
   let page = |name| place("user-settings-content", None, &[TestPathEntry::Name(name)]);
   assert!(page("my-account").is_some());
   assert_ne!(page("my-account"), page("appearance"));
}

#[test]
fn every_switch_can_be_turned_off_and_is_on() {
   use crate::plugins::api::SettingKind;
   let switches = SPEC.settings.iter().filter(|setting| matches!(setting.kind, SettingKind::Bool { default: true }));
   assert_eq!(switches.count(), 4);
}
