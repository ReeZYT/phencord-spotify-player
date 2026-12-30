//! What your friends in Discord listen to on Spotify. Spotify itself doesn't tell
//! that to other apps, but Discord shows it in their status.
//!
//! Nothing of this is saved.

use std::{
   collections::HashMap,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
};

use serde_json::Value;

use super::{
   source::{
      listening,
      now_ms,
   },
   state::Song,
};

const FRIEND: u64 = 1;
/// Their status is sometimes a bit late with the next song.
const PATIENCE_MS: u64 = 15_000;
const MAX_SHOWN: usize = 40;

/// The song in somebody's status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Heard {
   pub(super) song:       Song,
   pub(super) cover_url:  Option<String>,
   /// When it was at the beginning, in ms since 1970.
   pub(super) started:    u64,
   /// When it was gone, `None` while it's still there.
   pub(super) stopped:    Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Friend {
   pub(super) id:     u64,
   pub(super) name:   String,
   pub(super) avatar: Option<String>,
   pub(super) heard:  Heard,
}

impl Heard {
   fn read(activities: &Value, time: u64) -> Option<Self> {
      let (song, cover_url) = activities.as_array()?.iter().find_map(|one| listening(one, time))?;
      let started = song.position.map_or(time, |position| position.at.saturating_sub(position.ms));
      Some(Self {
         song,
         cover_url,
         started,
         stopped: None,
      })
   }

   pub(super) fn is_live(&self, time: u64) -> bool {
      self.stopped.is_none() && time < self.end() + PATIENCE_MS
   }

   fn end(&self) -> u64 {
      self.started + self.song.duration_ms
   }

   /// When it was heard the last time.
   pub(super) fn last(&self, time: u64) -> u64 {
      self.stopped.unwrap_or(time).min(self.end())
   }

   /// The status is sent again for all kinds of reasons.
   fn is_same(&self, other: &Self) -> bool {
      self.song.link == other.song.link
         && self.song.title == other.song.title
         && self.started.abs_diff(other.started) < 1_500
   }
}

#[derive(Default)]
struct Person {
   name:   String,
   avatar: Option<String>,
   heard:  Option<Heard>,
}

/// Your friends by their id, `None` until Discord has told us who that is.
static FRIENDS: Mutex<Option<HashMap<u64, Person>>> = Mutex::new(None);

/// Nothing in `library` may be called while this is locked.
fn friends() -> MutexGuard<'static, Option<HashMap<u64, Person>>> {
   FRIENDS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn id(value: &Value) -> Option<u64> {
   value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

impl Person {
   fn read(user: &Value, nickname: &Value) -> Self {
      let names = [nickname, &user["global_name"], &user["username"]];
      let name = names.into_iter().filter_map(Value::as_str).find(|name| !name.is_empty());
      let avatar = id(&user["id"]).zip(user["avatar"].as_str());
      Self {
         name:   name.unwrap_or("?").to_owned(),
         avatar: avatar.map(|(id, hash)| format!("https://cdn.discordapp.com/avatars/{id}/{hash}.png?size=128")),
         heard:  None,
      }
   }
}

/// Call this with every event from Discord. Returns whether somebody plays
/// something else now.
pub(super) fn on_event(event: &str, data: &Value) -> bool {
   let time = now_ms();
   let mut friends = friends();
   match event {
      "READY" => {
         *friends = Some(everybody(data));
         true
      },
      "READY_SUPPLEMENTAL" => {
         let presences = data["merged_presences"]["friends"].as_array();
         let Some((friends, presences)) = friends.as_mut().zip(presences) else {
            return false;
         };
         for presence in presences {
            update(friends, &presence["user_id"], &presence["activities"], time);
         }
         true
      },
      "PRESENCE_UPDATE" => {
         let friends = friends.as_mut();
         friends.is_some_and(|friends| update(friends, &data["user"]["id"], &data["activities"], time))
      },
      "RELATIONSHIP_ADD" if data["type"] == FRIEND => {
         if let Some((friends, id)) = friends.as_mut().zip(id(&data["id"])) {
            friends.insert(id, Person::read(&data["user"], &data["nickname"]));
         }
         false
      },
      "RELATIONSHIP_REMOVE" => {
         let removed = friends.as_mut().zip(id(&data["id"])).and_then(|(friends, id)| friends.remove(&id));
         removed.is_some_and(|person| person.heard.is_some())
      },
      _ => false,
   }
}

/// Discord doesn't repeat the users in the list of friends.
fn everybody(ready: &Value) -> HashMap<u64, Person> {
   let list = |value: &'_ Value| value.as_array().cloned().unwrap_or_default();
   let users: HashMap<_, _> = list(&ready["users"]).into_iter().map(|user| (id(&user["id"]), user)).collect();
   let friends = list(&ready["relationships"]).into_iter().filter(|other| other["type"] == FRIEND);
   friends
      .filter_map(|friend| {
         let id = id(&friend["id"]).or_else(|| id(&friend["user_id"]))?;
         let user = if friend["user"].is_object() { &friend["user"] } else { users.get(&Some(id))? };
         Some((id, Person::read(user, &friend["nickname"])))
      })
      .collect()
}

fn update(friends: &mut HashMap<u64, Person>, user: &Value, activities: &Value, time: u64) -> bool {
   let Some(person) = id(user).and_then(|id| friends.get_mut(&id)) else {
      return false;
   };
   match (&mut person.heard, Heard::read(activities, time)) {
      (Some(old), Some(new)) if old.stopped.is_none() && old.is_same(&new) => return false,
      (old, Some(new)) => *old = Some(new),
      (Some(old), None) if old.stopped.is_none() => old.stopped = Some(time),
      _ => return false,
   }
   true
}

/// Everyone who has listened to something since Discord was started. First the ones
/// who still do, then the last ones. `None` if we don't know who your friends are.
pub(super) fn shown(time: u64) -> Option<Vec<Friend>> {
   let friends = friends();
   let mut shown: Vec<_> = friends.as_ref()?.iter().filter_map(friend).collect();
   shown.sort_by_key(|friend| {
      let is_live = friend.heard.is_live(time);
      let last = if is_live { 0 } else { friend.heard.last(time) };
      (!is_live, std::cmp::Reverse(last), friend.name.to_lowercase())
   });
   shown.truncate(MAX_SHOWN);
   Some(shown)
}

/// Addresses of everything that is shown for them.
pub(super) fn pictures() -> Vec<String> {
   let shown = shown(now_ms()).unwrap_or_default().into_iter();
   shown.flat_map(|friend| [friend.avatar, friend.heard.cover_url]).flatten().collect()
}

pub(super) fn find(id: u64) -> Option<Friend> {
   friends().as_ref()?.get_key_value(&id).and_then(friend)
}

fn friend((&id, person): (&u64, &Person)) -> Option<Friend> {
   Some(Friend {
      id,
      name:   person.name.clone(),
      avatar: person.avatar.clone(),
      heard:  person.heard.clone()?,
   })
}

#[cfg(test)]
pub(super) mod tests {
   use serde_json::json;

   use super::*;

   fn activities(title: &str, started: u64) -> Value {
      json!([{
         "type": 2,
         "name": "Spotify",
         "details": title,
         "state": "Somebody",
         "sync_id": title,
         "timestamps": { "start": started, "end": started + 200_000 },
         "assets": { "large_image": "spotify:ab67", "large_text": "Album" },
      }])
   }

   /// Two friends and somebody else. Anna plays this, 10 seconds of it are over.
   pub(in super::super) fn anna_plays(title: &str) {
      forget();
      on_event("READY", &json!({
         "users": [
            { "id": "1", "username": "anna", "global_name": "Anna", "avatar": "abc" },
            { "id": "2", "username": "ben" },
         ],
         "relationships": [
            { "id": "1", "type": 1 },
            { "id": "2", "type": 1, "nickname": "Benny" },
            { "id": "3", "type": 3, "user": { "id": "3", "username": "nobody" } },
         ],
      }));
      play(1, title);
   }

   pub(in super::super) fn play(id: u64, title: &str) -> bool {
      let activities = activities(title, now_ms() - 10_000);
      on_event("PRESENCE_UPDATE", &json!({ "user": { "id": id.to_string() }, "activities": activities }))
   }

   pub(in super::super) fn pause(id: u64) -> bool {
      on_event("PRESENCE_UPDATE", &json!({ "user": { "id": id.to_string() }, "activities": [] }))
   }

   pub(in super::super) fn forget() {
      *friends() = None;
   }

   #[test]
   fn knows_what_friends_listen_to() {
      let _lock = super::super::tests::lock();
      let names = || shown(now_ms()).map(|all| all.into_iter().map(|one| one.name).collect::<Vec<_>>());
      forget();
      assert!(!play(1, "Early") && names().is_none());

      anna_plays("One");
      let anna = find(1).unwrap();
      assert_eq!(anna.heard.song.link.as_deref(), Some("spotify:track:One"));
      assert!(anna.avatar.unwrap().contains("/1/abc.png") && anna.heard.is_live(now_ms()));
      assert!(!play(1, "One"), "it's still the same song");
      assert!(!play(3, "One") && !play(4, "One"), "that's not a friend");
      assert!(play(2, "Two"));
      assert_eq!(names().unwrap(), ["Anna", "Benny"]);
      assert!(pause(1) && !pause(1));
      assert_eq!(names().unwrap(), ["Benny", "Anna"]);
      assert!(!find(1).unwrap().heard.is_live(now_ms()));

      on_event("RELATIONSHIP_REMOVE", &json!({ "id": "2", "type": 1 }));
      assert_eq!(names().unwrap(), ["Anna"]);
      forget();
   }

   #[test]
   fn also_knows_who_was_listening_before_discord_started() {
      let _lock = super::super::tests::lock();
      anna_plays("One");
      let presence = json!({ "user_id": "2", "activities": activities("Two", now_ms()) });
      assert!(on_event("READY_SUPPLEMENTAL", &json!({ "merged_presences": { "friends": [presence] } })));
      assert_eq!(find(2).unwrap().heard.song.title, "Two");
      forget();
   }

   #[test]
   fn a_status_that_never_ends_is_over_some_day() {
      let heard = Heard::read(&activities("One", 1_000), 2_000).unwrap();
      assert!(heard.is_live(200_000) && !heard.is_live(300_000));
      assert_eq!(heard.last(300_000), 201_000);
   }
}
