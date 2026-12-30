//! What the player says, in English or German.
//!
//! The code only has the English texts, `german` knows what they are in German.
//! Everything that isn't in there stays English.

mod german;
#[cfg(test)] mod tests;

use std::sync::atomic::{
   AtomicU8,
   Ordering,
};

use german::german;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Language {
   English,
   German,
}

impl Language {
   pub(super) const ALL: [Self; 2] = [Self::English, Self::German];

   /// What it's called in its own language.
   pub(super) const fn name(self) -> &'static str {
      match self {
         Self::English => "English",
         Self::German => "Deutsch",
      }
   }

   /// How it's saved.
   pub(super) const fn code(self) -> &'static str {
      match self {
         Self::English => "en",
         Self::German => "de",
      }
   }

   /// Also understands longer ones like `de-AT`.
   pub(super) fn from_code(code: &str) -> Option<Self> {
      let short = code.split('-').next()?;
      Self::ALL.into_iter().find(|language| language.code().eq_ignore_ascii_case(short))
   }
}

/// Position in [`Language::ALL`].
static CURRENT: AtomicU8 = AtomicU8::new(0);

pub(super) fn set(language: Language) {
   CURRENT.store(language as u8, Ordering::Relaxed);
}

fn current() -> Language {
   let index = usize::from(CURRENT.load(Ordering::Relaxed));
   Language::ALL.get(index).copied().unwrap_or(Language::English)
}

/// The text in the language that is used right now.
pub(super) fn say(text: &str) -> &str {
   match current() {
      Language::English => text,
      Language::German => german(text).unwrap_or(text),
   }
}

/// The same for a text with `{}` in it, `value` goes there.
pub(super) fn say_with(text: &str, value: impl std::fmt::Display) -> String {
   say(text).replacen("{}", &value.to_string(), 1)
}
