//! What was chosen in the player itself and not in Phencord's settings. Phencord
//! saves it for us.

use std::{
   ops::RangeInclusive,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
      atomic::{
         AtomicBool,
         Ordering,
      },
   },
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
   library::OwnSort,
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

/// How wide the left and the right side of the big player are, before Discord's zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Widths {
   pub(super) lists: f32,
   pub(super) side:  f32,
}

impl Widths {
   pub(super) const NORMAL: Self = Self {
      lists: 264.0,
      side:  320.0,
   };
   const LISTS: RangeInclusive<f32> = 220.0..=440.0;
   const SIDE: RangeInclusive<f32> = 280.0..=640.0;

   fn limited(self) -> Self {
      Self {
         lists: self.lists.clamp(*Self::LISTS.start(), *Self::LISTS.end()).round(),
         side:  self.side.clamp(*Self::SIDE.start(), *Self::SIDE.end()).round(),
      }
   }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Preferences {
   /// Whether the small player is only one row.
   pub(super) is_folded: bool,
   /// `None` is the one of Windows.
   pub(super) language:  Option<Language>,
   pub(super) sound:     Sound,
   pub(super) bar:       BarStyle,
   pub(super) shortcuts: Chosen,
   /// Whether the big player is as large as Discord's window.
   pub(super) is_full:   bool,
   pub(super) widths:    Widths,
   pub(super) own_sort:  OwnSort,
   /// Your lists that are always at the top, see `library::List::pin`.
   pub(super) pins:      Vec<String>,
}

/// Whether something was changed that Phencord hasn't saved yet.
static HAS_CHANGED: AtomicBool = AtomicBool::new(false);
static CURRENT: Mutex<Preferences> = Mutex::new(Preferences::DEFAULT);

fn shared() -> MutexGuard<'static, Preferences> {
   CURRENT.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn current() -> Preferences {
   shared().clone()
}

/// For everything that isn't only a click, see [`on_action`].
pub(super) fn change(change: impl FnOnce(&mut Preferences)) {
   let mut shared = shared();
   let before = shared.clone();
   change(&mut shared);
   shared.widths = shared.widths.limited();
   if *shared != before {
      HAS_CHANGED.store(true, Ordering::Relaxed);
   }
}

/// Whether Phencord has to save them. Only the first time after a change.
pub(super) fn take_changed() -> bool {
   HAS_CHANGED.swap(false, Ordering::Relaxed)
}

/// Keeps this list at the top, or stops that. For `link` see `library::List::pin`.
pub(super) fn pin(link: &str) {
   change(|preferences| {
      let count = preferences.pins.len();
      preferences.pins.retain(|pin| pin != link);
      if preferences.pins.len() == count {
         preferences.pins.push(link.to_owned());
      }
   });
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
      is_full:   false,
      widths:    Widths::NORMAL,
      own_sort:  OwnSort::Spotify,
      pins:      Vec::new(),
   };

   fn from_json(json: &Value) -> Self {
      let loudness = json["loudness"].as_str();
      let bar = json["bar"].as_str();
      let own_sort = json["own_sort"].as_str();
      let width = |name: &str, normal: f32| json["widths"][name].as_f64().map_or(normal, |width| width as f32);
      let pins = json["pins"].as_array().into_iter().flatten().filter_map(Value::as_str);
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
         is_full:   json["full"] == true,
         widths:    Widths {
            lists: width("lists", Widths::NORMAL.lists),
            side:  width("side", Widths::NORMAL.side),
         }
         .limited(),
         own_sort:  OwnSort::ALL.into_iter().find(|one| Some(one.code()) == own_sort).unwrap_or_default(),
         pins:      pins.map(str::to_owned).collect(),
      }
   }

   pub(super) fn to_json(&self) -> Value {
      json!({
         "folded": self.is_folded,
         "language": self.language.map(Language::code),
         "loudness": self.sound.loudness.map(Loudness::code),
         "exclusive": self.sound.is_exclusive,
         "bar": self.bar.code(),
         "shortcuts": self.shortcuts.map(|keys| keys.map_or(0, Keys::number)),
         "full": self.is_full,
         "widths": { "lists": self.widths.lists, "side": self.widths.side },
         "own_sort": self.own_sort.code(),
         "pins": self.pins,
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
   *shared() = Preferences::from_json(saved);
   language::set(language());
}

/// Returns `false` if the click is for something else.
pub(super) fn on_action(action: UiAction) -> bool {
   let is_mine = shared().change(action);
   if action.key == view::LANGUAGE {
      language::set(language());
   }
   is_mine
}

/// The one that was chosen, or the first one of Windows that we know.
pub(super) fn language() -> Language {
   let automatic = || source::languages().iter().find_map(|code| Language::from_code(code));
   current().language.or_else(automatic).unwrap_or(Language::English)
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
   fn remembers_what_was_dragged_and_pinned() {
      let _lock = super::super::tests::lock();
      let before = current();
      take_changed();
      pin("liked");
      pin("spotify:album:1");
      pin("liked");
      change(|preferences| preferences.widths.side = 9_000.0);
      let saved = Preferences::from_json(&current().to_json());
      assert_eq!(saved, current());
      assert_eq!((saved.pins, saved.widths.side), (vec!["spotify:album:1".to_owned()], 640.0));
      assert!(take_changed() && !take_changed());
      change(|preferences| *preferences = before);
      take_changed();
   }

   #[test]
   fn understands_what_older_versions_saved() {
      assert!(Preferences::from_json(&json!({ "folded": true })).is_folded);
   }
}
