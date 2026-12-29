//! Small buttons that choose what is shown below them.

use phencord_themes::{
   AlignVal,
   ElementStyle,
};

use super::{
   super::{
      super::{
         library::Filter,
         parts::Panel,
      },
      style::{
         boxed,
         edges,
         panel,
         px,
         round,
      },
      tokens::{
         DARK,
         Font,
         WHITE,
         ground,
      },
   },
   pieces::words,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const HEIGHT: f32 = 28.0;
/// Together with the space around it.
pub(super) const ROW: f32 = HEIGHT + 12.0;

const fn name(filter: Filter) -> &'static str {
   match filter {
      Filter::All => "All",
      Filter::Songs => "Songs",
      Filter::Playlists => "Playlists",
      Filter::Albums => "Albums",
      Filter::Artists => "Artists",
   }
}

/// `key` is the action of a click, its argument is the position in `filters`.
pub(super) fn chips(filters: &[Filter], chosen: Filter, key: u32) -> Ui {
   let chip = |(&filter, index): (&Filter, u64)| {
      let is_chosen = filter == chosen;
      let look = ElementStyle {
         align_items: Some(AlignVal::Center),
         height: px(HEIGHT),
         padding: edges(0.0, 11.0, 0.0, 11.0),
         corner_radii: round(HEIGHT / 2.0),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      let color = if is_chosen { DARK } else { UiColor::Strong };
      boxed(Panel {
         press: Some(UiAction::new(key, index)),
         ground: Some(if is_chosen { (WHITE, 1.0) } else { (UiColor::Muted, ground::CHOSEN) }),
         ..panel(look, vec![words(name(filter), Font { size: 13.0, ..Font::BUTTON }, 100.0, color)])
      })
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(6.0),
      height: px(ROW),
      padding: edges(0.0, 8.0, 0.0, 8.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, filters.iter().zip(0..).map(chip).collect()))
}
