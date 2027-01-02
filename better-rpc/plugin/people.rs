//! Knows what others play, and makes a preset of it. It listens to what Discord's servers say
//! anyway, and forgets everything when Discord closes.

use std::{
   collections::HashMap,
   io::Read as _,
   sync::{
      LazyLock,
      Mutex,
      MutexGuard,
      PoisonError,
   },
   time::{
      Duration,
      Instant,
   },
};

use anyhow::{
   Context as _,
   Result,
};
use serde_json::Value;

use super::{
   activity::Activity,
   changes,
   copied::{
      self,
      Copied,
      number,
   },
   redraw,
   texts::say_with,
};
use crate::plugins::api::{
   UiNode,
   actions::{
      ToastKind,
      toast,
   },
};

/// The username in a profile, its id goes on with the person.
pub(super) const USERNAME: &str = "profile-open-username-";
/// Around a profile that pops up, its number is the person.
const PROFILE: &str = "profile-loading";
/// Nobody has more at once.
const MOST: usize = 4;
const TIMEOUT: Duration = Duration::from_secs(8);
const MAX_BYTES: u64 = 256 * 1024;

/// A profile draws the name a bit before or after the activity.
const TOGETHER: Duration = Duration::from_millis(500);

/// Whose profile was drawn last, that's the one on top.
static DRAWN: Mutex<Option<(u64, Instant)>> = Mutex::new(None);

/// Only people who do something.
fn people() -> MutexGuard<'static, HashMap<u64, Vec<Copied>>> {
   static PEOPLE: LazyLock<Mutex<HashMap<u64, Vec<Copied>>>> = LazyLock::new(Mutex::default);
   PEOPLE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the servers have said.
pub(super) fn listen(event: &str, data: &Value) {
   match event {
      // A new connection, everything comes again.
      "READY" => {
         people().clear();
         learn(&data["presences"]);
      },
      "READY_SUPPLEMENTAL" => learn(&data["merged_presences"]),
      "GUILD_CREATE" | "GUILD_MEMBERS_CHUNK" => learn(&data["presences"]),
      "GUILD_MEMBER_LIST_UPDATE" => learn(&data["ops"]),
      "PRESENCE_UPDATE" => learn(data),
      _ => {},
   }
}

/// Everybody in there, no matter how deep.
fn learn(json: &Value) {
   if let Some(activities) = json["activities"].as_array() {
      let user = number(&json["user_id"]).or_else(|| number(&json["user"]["id"]));
      if let Some(user) = user {
         let activities: Vec<_> = activities.iter().filter_map(copied::from_json).take(MOST).collect();
         if activities.is_empty() {
            people().remove(&user);
         } else {
            people().insert(user, activities);
         }
      }
      return;
   }
   match json {
      Value::Array(all) => all.iter().for_each(learn),
      Value::Object(all) => all.values().filter(|value| value.is_array() || value.is_object()).for_each(learn),
      _ => {},
   }
}

/// A name in a profile was drawn.
pub(super) fn drawn(node: &UiNode<'_>) {
   let ids = [node.automation_id(), node.id_name()];
   let in_id = ids.into_iter().flatten().find_map(|id| id.strip_prefix(USERNAME)?.parse().ok());
   if let Some(user) = in_id.or_else(|| node.ancestor_number(PROFILE)).filter(|user| *user != 0) {
      is_on_top(user);
   }
}

pub(super) fn is_on_top(user: u64) {
   *DRAWN.lock().unwrap_or_else(PoisonError::into_inner) = Some((user, Instant::now()));
}

/// Whose profile is on top. `None` if the last one that says it was there before `opened`.
pub(super) fn on_top(opened: Option<Instant>) -> Option<u64> {
   let (user, at) = (*DRAWN.lock().unwrap_or_else(PoisonError::into_inner))?;
   opened.is_none_or(|opened| at + TOGETHER >= opened).then_some(user)
}

pub(super) fn does_something(user: u64) -> bool {
   people().contains_key(&user)
}

/// What everybody does, and who it is.
pub(super) fn everything() -> Vec<(u64, Copied)> {
   people().iter().flat_map(|(user, all)| all.iter().map(|copied| (*user, copied.clone()))).collect()
}

pub(super) fn count() -> usize {
   people().len()
}

pub(super) fn forget() {
   people().clear();
}

/// It was clicked. Without a picture Discord shows the icon of the game, so that one has to
/// be found first.
pub(super) fn keep(copied: Copied) {
   let Copied { activity, app_id, .. } = copied;
   let Some(app_id) = app_id.filter(|_| activity.large.is_empty() && !cfg!(test)) else {
      finish(activity);
      return;
   };
   let same = activity.clone();
   let thread = std::thread::Builder::new().name("phencord-rpc-icon".to_owned()).spawn(move || {
      let large = icon(app_id).unwrap_or_else(|e| {
         log::info!("better rpc: could not find an icon: {e:#}");
         String::new()
      });
      finish(Activity { large, ..activity });
   });
   if thread.is_err() {
      finish(same);
   }
}

fn finish(activity: Activity) {
   let title = activity.title.clone();
   let text = if changes::keep(activity) { "{} is one of your presets now" } else { "You have saved {} like this already" };
   if !cfg!(test) {
      toast(&say_with(text, &title), ToastKind::Success);
   }
   redraw();
}

fn icon(app_id: u64) -> Result<String> {
   let agent = ureq::AgentBuilder::new().timeout(TIMEOUT).redirects(0).https_only(true).build();
   let answer = agent.get(&format!("https://discord.com/api/v10/applications/{app_id}/rpc")).call()?;
   let mut json = Vec::new();
   answer.into_reader().take(MAX_BYTES).read_to_end(&mut json)?;
   let json: Value = serde_json::from_slice(&json)?;
   let hash = json["icon"].as_str().context("it has none")?;
   Ok(format!("https://cdn.discordapp.com/app-icons/{app_id}/{hash}.png?size=256"))
}
