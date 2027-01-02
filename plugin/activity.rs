//! Whether others see in your Discord status what you listen to. Discord has a
//! switch for that in User Settings > Connections, this is the same one.

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use serde_json::{
   Value,
   json,
};

use super::{
   source::{
      describe,
      linked_account,
      now_ms,
      path_of_account,
      pause_after,
   },
   worker,
};
use crate::plugins::api::actions::{
   Method,
   RestError,
   RestResponse,
   rest,
};

/// After that we don't expect an answer from Discord anymore.
const TIMEOUT_MS: u64 = 10_000;
const RETRY_NOT_LINKED_MS: u64 = 5 * 60_000;

struct Switch {
   /// Id of the Spotify account, `None` until Discord has told us.
   account:    Option<String>,
   /// What the button shows.
   is_shown:   bool,
   /// What Discord has saved, that's the same unless we are still changing it.
   is_saved:   bool,
   /// When the last change was sent, `None` if there is an answer.
   changed_at: Option<u64>,
   /// Don't ask Discord before this.
   ask_at:     u64,
   /// How often Discord gave no answer in a row.
   failures:   u32,
   /// Goes up with every click, answers from before that are outdated.
   revision:   u64,
}

static SWITCH: Mutex<Switch> = Mutex::new(Switch::new(0));

fn shared() -> MutexGuard<'static, Switch> {
   SWITCH.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What Discord should save: the account, and whether its songs are shown.
type Change = (String, bool);

impl Switch {
   const fn new(revision: u64) -> Self {
      Self {
         account: None,
         is_shown: true,
         is_saved: true,
         changed_at: None,
         ask_at: 0,
         failures: 0,
         revision,
      }
   }

   fn is_changing(&self, time: u64) -> bool {
      self.changed_at.is_some_and(|at| time < at + TIMEOUT_MS)
   }

   /// Whether to ask Discord now.
   fn asks(&mut self, time: u64) -> bool {
      let is_due = time >= self.ask_at && !self.is_changing(time);
      if is_due {
         self.ask_at = time + TIMEOUT_MS;
      }
      is_due
   }

   /// Discord's answer to that, `None` if there was none.
   fn answered(&mut self, revision: u64, connections: Option<&Value>, time: u64) {
      if revision != self.revision {
         self.ask_at = 0;
         return;
      }
      let Some(connections) = connections else {
         self.ask_at = time + pause_after(self.failures);
         self.failures += 1;
         return;
      };
      self.failures = 0;
      let account = linked_account(connections);
      self.account = account.and_then(|account| account["id"].as_str()).map(str::to_owned);
      self.is_saved = account.is_none_or(|account| account["show_activity"] != false);
      self.is_shown = self.is_saved;
      self.ask_at = if self.account.is_some() { u64::MAX } else { time + RETRY_NOT_LINKED_MS };
   }

   fn show(&mut self, is_shown: bool, time: u64) -> Option<Change> {
      self.account.as_ref()?;
      self.is_shown = is_shown;
      self.revision += 1;
      self.next(time)
   }

   /// Only one at a time, or they could arrive in the wrong order.
   fn next(&mut self, time: u64) -> Option<Change> {
      if self.is_shown == self.is_saved || self.is_changing(time) {
         return None;
      }
      self.changed_at = Some(time);
      Some((self.account.clone()?, self.is_shown))
   }

   /// Discord's answer to a change. Returns what has to be sent after it.
   fn changed(&mut self, is_shown: bool, has_worked: bool, time: u64) -> Option<Change> {
      self.changed_at = None;
      if has_worked {
         self.is_saved = is_shown;
      } else if self.is_shown == is_shown {
         // The button goes back to what it really is.
         self.is_shown = self.is_saved;
      }
      self.next(time)
   }
}

/// `None` as long as we don't know it, or if no Spotify account is linked.
pub(super) fn is_shown() -> Option<bool> {
   let switch = shared();
   switch.account.as_ref().map(|_| switch.is_shown)
}

/// Asks Discord for it if that's necessary. The answer comes later.
pub(super) fn keep_up(time: u64) {
   let revision = {
      let mut switch = shared();
      if !switch.asks(time) {
         return;
      }
      switch.revision
   };
   let is_sent = rest(Method::Get, "/users/@me/connections", None, move |answer| {
      let connections = answer.ok().and_then(|answer| serde_json::from_slice(&answer.body).ok());
      answered(revision, connections.as_ref());
   });
   if !is_sent {
      answered(revision, None);
   }
}

fn answered(revision: u64, connections: Option<&Value>) {
   let before = is_shown();
   shared().answered(revision, connections, now_ms());
   if is_shown() != before {
      worker::redraw(false);
   }
}

/// Shows others what you listen to, or hides it.
pub(super) fn show(is_shown: bool) {
   let change = shared().show(is_shown, now_ms());
   send(change);
   worker::redraw(false);
}

fn send(change: Option<Change>) {
   let Some((account, is_shown)) = change else {
      return;
   };
   let body = json!({ "show_activity": is_shown });
   let is_sent = rest(Method::Patch, &path_of_account(&account), Some(body), move |answer| changed(is_shown, answer));
   if !is_sent {
      changed(is_shown, Err(RestError::Transport));
   }
}

fn changed(is_shown: bool, answer: Result<RestResponse, RestError>) {
   if let Err(e) = &answer {
      log::info!("spotify player: Discord didn't change whether your songs are shown: {}", describe(e));
   }
   let next = shared().changed(is_shown, answer.is_ok(), now_ms());
   send(next);
   worker::redraw(false);
}

/// Call this with every event from Discord. Returns whether [`keep_up`] has
/// something to do.
pub(super) fn on_event(event: &str) -> bool {
   match event {
      // Could be another account now.
      "READY" => stop(),
      // Also changed in Discord's settings or on your phone.
      "USER_CONNECTIONS_UPDATE" => shared().ask_at = 0,
      _ => return false,
   }
   true
}

pub(super) fn stop() {
   let mut switch = shared();
   *switch = Switch::new(switch.revision + 1);
}

#[cfg(test)]
mod tests {
   use super::*;

   fn connections(is_shown: bool) -> Value {
      json!([
         { "type": "steam", "id": "1", "show_activity": !is_shown },
         { "type": "spotify", "id": "lukas", "show_activity": is_shown },
      ])
   }

   fn known(is_shown: bool) -> Switch {
      let mut switch = Switch::new(0);
      assert!(switch.asks(0));
      switch.answered(0, Some(&connections(is_shown)), 0);
      switch
   }

   fn change(is_shown: bool) -> Option<Change> {
      Some(("lukas".to_owned(), is_shown))
   }

   #[test]
   fn asks_until_it_knows_the_account() {
      let mut switch = Switch::new(0);
      assert!(switch.show(false, 0).is_none(), "nothing to change yet");
      assert!(switch.asks(0) && !switch.asks(1));
      let revision = switch.revision;
      switch.answered(revision, None, 100);
      assert!(!switch.asks(1_000) && switch.asks(1_100));
      switch.answered(revision, Some(&json!([])), 2_000);
      assert!(switch.account.is_none() && !switch.asks(100_000) && switch.asks(302_000));
      switch.answered(revision, Some(&connections(false)), 302_000);
      assert!(switch.account.is_some() && !switch.is_shown);
      assert!(!switch.asks(u64::MAX - 1));
   }

   #[test]
   fn sends_one_change_at_a_time() {
      let mut switch = known(true);
      assert_eq!(switch.show(false, 0), change(false));
      // Two quick clicks while that's on the way.
      assert_eq!(switch.show(true, 10), None);
      assert_eq!(switch.show(false, 20), None);
      assert_eq!(switch.show(true, 30), None);
      assert!(switch.is_shown);
      assert_eq!(switch.changed(false, true, 100), change(true));
      assert_eq!(switch.changed(true, true, 200), None);
      assert!(switch.is_shown && switch.is_saved);
   }

   #[test]
   fn goes_back_if_discord_refuses() {
      let mut switch = known(true);
      assert_eq!(switch.show(false, 0), change(false));
      assert!(!switch.is_shown);
      assert_eq!(switch.changed(false, false, 100), None);
      assert!(switch.is_shown);
      // No answer at all doesn't block it forever.
      assert_eq!(switch.show(false, 200), change(false));
      assert_eq!(switch.show(true, 300), None);
      assert_eq!(switch.show(false, 200 + TIMEOUT_MS), change(false));
   }

   #[test]
   fn ignores_answers_from_before_a_click() {
      let mut switch = known(true);
      switch.ask_at = 0;
      assert!(switch.asks(0));
      let revision = switch.revision;
      assert_eq!(switch.show(false, 10), change(false));
      switch.answered(revision, Some(&connections(true)), 20);
      assert!(!switch.is_shown && !switch.asks(30));
      assert_eq!(switch.changed(false, true, 40), None);
      assert!(switch.asks(50));
   }
}
