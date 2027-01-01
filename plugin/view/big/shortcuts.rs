//! The part of your profile where you choose the shortcuts.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   JustifyVal,
};

use super::{
   super::{
      super::{
         keyboard::COMBOS,
         language::say,
         shortcuts::{
            Chosen,
            Shortcut,
            Status,
            choose,
            status,
         },
      },
      SET_SHORTCUT,
      SHORTCUT,
      style::{
         FULL,
         boxed,
         edges,
         panel,
         px,
      },
      tokens::Font,
   },
   pieces::{
      rest,
      words,
   },
   profile::setting,
   scroller::Row,
   search::cross,
   states::{
      button,
      paragraph,
   },
};
use crate::plugins::api::{
   UiAction,
   UiColor,
};

const ROW: f32 = 52.0;
const NOTE: f32 = 44.0;
const COMBO: f32 = 30.0;

/// `width` is the one of the whole page.
pub(super) fn rows<'a>(chosen: Chosen, width: f32) -> impl Iterator<Item = Row<'a>> {
   let note = Row::new(NOTE, move |_| {
      let look = ElementStyle {
         padding: edges(4.0, 8.0, 0.0, 8.0),
         ..ElementStyle::default()
      };
      let text = "They work everywhere, also while a game is in front. Other programs don't get these keys anymore";
      boxed(panel(look, vec![paragraph(text, Font::TINY, width - 48.0, UiColor::Muted)]))
   });
   let row = move |(index, shortcut): (usize, Shortcut)| {
      Row::new(ROW, move |_| {
         let keys = chosen[index];
         let status = status(index);
         let about = match status {
            Status::Normal => "",
            Status::Recording(problem) => problem.unwrap_or("Esc cancels, Del removes it"),
            Status::Taken => "Another program already uses these keys",
         };
         let text = match (status, keys) {
            (Status::Recording(_), _) => "Press the keys".to_owned(),
            (_, Some(keys)) => keys.name(),
            (_, None) => "Choose keys".to_owned(),
         };
         let mut parts = vec![button(&text, UiAction::new(SHORTCUT, index as u64))];
         if keys.is_some() {
            parts.push(cross("Remove", SET_SHORTCUT, choose(index, 0).arg, 24.0));
         }
         let look = ElementStyle {
            align_items: Some(AlignVal::Center),
            column_gap: px(6.0),
            ..ElementStyle::default()
         };
         setting(shortcut.name(), about, boxed(panel(look, parts)), width)
      })
   };
   Shortcut::ALL.into_iter().enumerate().map(row).chain([note])
}

/// The ones that are always the same and only work in the big player.
pub(super) fn fixed<'a>(width: f32) -> impl Iterator<Item = Row<'a>> {
   COMBOS.into_iter().map(move |(name, keys)| {
      Row::new(COMBO, move |_| {
         let look = ElementStyle {
            align_items: Some(AlignVal::Center),
            width: FULL,
            height: FULL,
            padding: edges(0.0, 8.0, 0.0, 8.0),
            ..ElementStyle::default()
         };
         let keys: Vec<_> = keys.split(" + ").map(say).collect();
         boxed(panel(look, vec![
            words(say(name), Font::TEXT, (width - 260.0).max(80.0), UiColor::Strong),
            rest(Some(words(&keys.join(" + "), Font::TEXT, 220.0, UiColor::Muted)), JustifyVal::End),
         ]))
      })
   })
}
