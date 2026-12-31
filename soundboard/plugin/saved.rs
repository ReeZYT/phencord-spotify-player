//! What you chose for your sounds. Phencord saves it for us.

use std::collections::{
   BTreeMap,
   BTreeSet,
};

use serde_json::{
   Value,
   json,
};

use crate::plugins::spotify_player::shortcuts::Keys;

/// In percent, for sounds that you haven't changed.
pub(super) const NORMAL_VOLUME: u16 = 100;
const MAX_RECENT: usize = 30;

/// The sounds in here are the ones of `files`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Saved {
   /// Whether you hear the sounds as well.
   pub(super) listens:    bool,
   /// How loud they are for you, in percent. Others don't notice it.
   pub(super) own_volume: u16,
   pub(super) volumes:    BTreeMap<String, u16>,
   pub(super) favorites:  BTreeSet<String>,
   /// The last one is the first.
   pub(super) recent:     Vec<String>,
   pub(super) keys:       BTreeMap<String, Keys>,
}

impl Saved {
   pub(super) const DEFAULT: Self = Self {
      listens:    true,
      own_volume: NORMAL_VOLUME,
      volumes:    BTreeMap::new(),
      favorites:  BTreeSet::new(),
      recent:     Vec::new(),
      keys:       BTreeMap::new(),
   };

   pub(super) fn from_json(json: &Value) -> Self {
      let names = |key: &str| {
         let names = json[key].as_array().into_iter().flatten();
         names.filter_map(|name| name.as_str().map(str::to_owned)).collect::<Vec<_>>()
      };
      let numbers = |key: &str| {
         let numbers = json[key].as_object().into_iter().flatten();
         numbers.filter_map(|(name, number)| Some((name.clone(), number.as_u64()?))).collect::<Vec<_>>()
      };
      let volume = |number: u64| number.min(u16::MAX.into()) as u16;
      Self {
         listens:    json["listens"] != false,
         own_volume: json["ownVolume"].as_u64().map_or(NORMAL_VOLUME, |number| number.min(100) as u16),
         volumes:    numbers("volumes").into_iter().map(|(name, number)| (name, volume(number))).collect(),
         favorites:  names("favorites").into_iter().collect(),
         recent:     names("recent"),
         keys:       numbers("keys").into_iter().filter_map(|(name, number)| Some((name, Keys::from_number(number)?))).collect(),
      }
   }

   pub(super) fn to_json(&self) -> Value {
      let keys: BTreeMap<_, _> = self.keys.iter().map(|(name, keys)| (name, keys.number())).collect();
      json!({
         "listens": self.listens,
         "ownVolume": self.own_volume,
         "volumes": self.volumes,
         "favorites": self.favorites,
         "recent": self.recent,
         "keys": keys,
      })
   }

   pub(super) fn was_played(&mut self, sound: &str) {
      self.recent.retain(|other| other != sound);
      self.recent.insert(0, sound.to_owned());
      self.recent.truncate(MAX_RECENT);
   }

   /// `None` takes them away. The same keys can't play two sounds.
   pub(super) fn set_keys(&mut self, sound: &str, keys: Option<Keys>) {
      self.keys.retain(|other, taken| other != sound && Some(*taken) != keys);
      self.keys.extend(keys.map(|keys| (sound.to_owned(), keys)));
   }

   /// The file has another name or folder now.
   pub(super) fn rename(&mut self, old: &str, new: &str) {
      if let Some(volume) = self.volumes.remove(old) {
         self.volumes.insert(new.to_owned(), volume);
      }
      if self.favorites.remove(old) {
         self.favorites.insert(new.to_owned());
      }
      if let Some(keys) = self.keys.remove(old) {
         self.keys.insert(new.to_owned(), keys);
      }
      for recent in self.recent.iter_mut().filter(|recent| *recent == old) {
         new.clone_into(recent);
      }
   }

   pub(super) fn forget(&mut self, sound: &str) {
      self.volumes.remove(sound);
      self.favorites.remove(sound);
      self.keys.remove(sound);
      self.recent.retain(|recent| recent != sound);
   }
}
