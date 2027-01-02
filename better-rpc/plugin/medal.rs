//! The tick for Medal. Every game can look like it's recorded with it, and go back.

use super::{
   activity::{
      Activity,
      Button,
   },
   games::{
      self,
      MEDAL,
   },
};

const IN_NAME: &str = " with Medal";

/// What was there before the tick, it comes back without it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Before {
   pub(super) name:       String,
   pub(super) details:    String,
   pub(super) state:      String,
   pub(super) small:      String,
   pub(super) small_text: String,
   pub(super) buttons:    [Button; 2],
}

pub(super) fn is_on(activity: &Activity) -> bool {
   activity.before_medal.is_some()
}

/// The name without what the tick has added.
pub(super) fn name_of_game(activity: &Activity) -> &str {
   let name = activity.name.trim();
   if is_on(activity) { name.strip_suffix(IN_NAME).unwrap_or(name) } else { name }
}

/// The name needs to be there already.
pub(super) fn add(activity: &mut Activity) {
   if is_on(activity) {
      return;
   }
   let button = |text: &str, url: &str| {
      Button {
         text: text.to_owned(),
         url:  url.to_owned(),
      }
   };
   let name = activity.name.trim().to_owned();
   // Medal doesn't write ROBLOX in capitals.
   let game = games::named(&name).map(|game| game.title).filter(|title| title.eq_ignore_ascii_case(&name)).unwrap_or(&name);
   activity.name = format!("{game}{IN_NAME}");
   activity.before_medal = Some(Box::new(Before {
      name:       name.clone(),
      details:    std::mem::replace(&mut activity.details, format!("Clipping {game}")),
      state:      std::mem::replace(&mut activity.state, IN_NAME.trim().to_owned()),
      small:      std::mem::replace(&mut activity.small, MEDAL.to_owned()),
      small_text: std::mem::replace(&mut activity.small_text, "Medal".to_owned()),
      buttons:    std::mem::replace(&mut activity.buttons, [
         button("Follow on Medal", "https://medal.tv"),
         button("Download Medal", "https://medal.tv/download"),
      ]),
   }));
}

pub(super) fn remove(activity: &mut Activity) {
   let Some(before) = activity.before_medal.take() else {
      return;
   };
   if let Some(game) = activity.name.trim().strip_suffix(IN_NAME) {
      activity.name = if before.name.eq_ignore_ascii_case(game) { before.name.clone() } else { game.to_owned() };
   }
   let Before { details, state, small, small_text, buttons, .. } = *before;
   activity.details = details;
   activity.state = state;
   activity.small = small;
   activity.small_text = small_text;
   activity.buttons = buttons;
}
