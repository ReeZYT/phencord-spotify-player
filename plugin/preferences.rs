//! What was chosen in the player itself and not in Phencord's settings. Phencord
//! saves it for us.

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
   effects::BarStyle,
   language::{
      self,
      Language,
   },
   shortcuts::{
      self,
      Chosen,
      Keys,
   },
   source,
   view,
};
use crate::plugins::api::UiAction;

/// Makes loud and quiet songs equally loud, the names are the ones of Soloist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Loudness {
   Off,
   Quiet,
   Normal,
   Loud,
}

impl Loudness {
   /// In the order of their buttons.
   pub(super) const ALL: [Self; 4] = [Self::Off, Self::Quiet, Self::Normal, Self::Loud];

   pub(super) const fn code(self) -> &'static str {
      match self {
         Self::Off => "off",
         Self::Quiet => "quiet",
         Self::Normal => "normal",
         Self::Loud => "loud",
      }
   }
}

/// How our own player sounds, see `soloist`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Sound {
   /// `None` leaves it as it is.
   pub(super) loudness:     Option<Loudness>,
   /// Nothing else can use the speakers then.
   pub(super) is_exclusive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Preferences {
   /// Whether the small player is only one row.
   pub(super) is_folded: bool,
   /// `None` is the one of Windows.
   pub(super) language:  Option<Language>,
   pub(super) sound:     Sound,
   pub(super) bar:       BarStyle,
   pub(super) shortcuts: Chosen,
}

static CURRENT: Mutex<Preferences> = Mutex::new(Preferences::DEFAULT);

fn shared() -> MutexGuard<'static, Preferences> {
   CURRENT.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn current() -> Preferences {
   *shared()
}

impl Preferences {
   const DEFAULT: Self = Self {
      is_folded: false,
      language:  None,
      sound:     Sound {
         loudness:     None,
         is_exclusive: false,
      },
      bar:       BarStyle::Normal,
      shortcuts: [None; _],
   };

   fn from_json(json: &Value) -> Self {
      let loudness = json["loudness"].as_str();
      let bar = json["bar"].as_str();
      let keys = |index: usize| Keys::from_number(json["shortcuts"][index].as_u64()?);
      Self {
         is_folded: json["folded"] == true,
         language:  json["language"].as_str().and_then(Language::from_code),
         sound:     Sound {
            loudness:     Loudness::ALL.into_iter().find(|one| Some(one.code()) == loudness),
            is_exclusive: json["exclusive"] == true,
         },
         bar:       BarStyle::ALL.into_iter().find(|one| Some(one.code()) == bar).unwrap_or(BarStyle::Normal),
         shortcuts: std::array::from_fn(keys),
      }
   }

   pub(super) fn to_json(self) -> Value {
      json!({
         "folded": self.is_folded,
         "language": self.language.map(Language::code),
         "loudness": self.sound.loudness.map(Loudness::code),
         "exclusive": self.sound.is_exclusive,
         "bar": self.bar.code(),
         "shortcuts": self.shortcuts.map(|keys| keys.map_or(0, Keys::number)),
      })
   }

   /// Returns whether the click has changed something.
   fn change(&mut self, action: UiAction) -> bool {
      let index = action.arg as usize;
      match action.key {
         view::FOLD => self.is_folded = !self.is_folded,
         // The first button is the one for "Automatic".
         view::LANGUAGE => self.language = index.checked_sub(1).and_then(|index| Language::ALL.get(index)).copied(),
         view::LOUDNESS => self.sound.loudness = Loudness::ALL.get(index).copied(),
         view::EXCLUSIVE => self.sound.is_exclusive = index == 1,
         view::BAR_STYLE => self.bar = BarStyle::ALL.get(index).copied().unwrap_or(BarStyle::Normal),
         view::SET_SHORTCUT => shortcuts::change(&mut self.shortcuts, action.arg),
         _ => return false,
      }
      true
   }
}

pub(super) fn load(saved: &Value) {
   let new = Preferences::from_json(saved);
   *shared() = new;
   speak(new.language);
}

/// Returns `false` if the click is for something else.
pub(super) fn on_action(action: UiAction) -> bool {
   let mut preferences = shared();
   let is_mine = preferences.change(action);
   let language = preferences.language;
   drop(preferences);
   if action.key == view::LANGUAGE {
      speak(language);
   }
   is_mine
}

fn speak(chosen: Option<Language>) {
   let automatic = || source::languages().iter().find_map(|code| Language::from_code(code));
   language::set(chosen.or_else(automatic).unwrap_or(Language::English));
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn remembers_everything() {
      let mut preferences = Preferences::from_json(&Value::Null);
      assert_eq!(preferences, Preferences::DEFAULT);
      let clicks = [(view::FOLD, 0), (view::LANGUAGE, 2), (view::LOUDNESS, 1), (view::EXCLUSIVE, 1), (view::BAR_STYLE, 2), (view::SET_SHORTCUT, 0x0001_0250)];
      for (key, arg) in clicks {
         assert!(preferences.change(UiAction::new(key, arg)));
      }
      assert!(preferences.is_folded && preferences.sound.is_exclusive);
      assert_eq!(preferences.language, Some(Language::German));
      assert_eq!(preferences.bar, BarStyle::Pulse);
      assert_eq!(preferences.shortcuts[1].unwrap().name(), "Ctrl + P");
      assert_eq!(preferences.sound.loudness, Some(Loudness::Quiet));
      assert_eq!(Preferences::from_json(&preferences.to_json()), preferences);
      preferences.change(UiAction::new(view::LANGUAGE, 0));
      assert_eq!(preferences.language, None);
      assert!(!preferences.change(UiAction::new(view::TOGGLE, 0)));
   }

   #[test]
   fn understands_what_older_versions_saved() {
      assert!(Preferences::from_json(&json!({ "folded": true })).is_folded);
   }
}
