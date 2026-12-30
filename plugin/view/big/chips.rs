//! Small buttons that choose what is shown below them.

use phencord_themes::{
   AlignVal,
   ElementStyle,
};

use super::{
   super::{
      super::{
         language::say,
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
      Filter::Podcasts => "Podcasts",
   }
}

/// `key` is the action of a click, its argument is the position in `filters`.
pub(super) fn chips(filters: &[Filter], chosen: Filter, key: u32) -> Ui {
   filter_row(filters, chosen, key, &NORMAL)
}

/// The same for the lists on the left, there is less space.
pub(super) fn small_chips(filters: &[Filter], chosen: Filter, key: u32) -> Ui {
   filter_row(filters, chosen, key, &SMALL)
}

fn filter_row(filters: &[Filter], chosen: Filter, key: u32, size: &Size) -> Ui {
   let names: Vec<_> = filters.iter().map(|&filter| name(filter)).collect();
   let chosen = filters.iter().position(|&filter| filter == chosen);
   let look = ElementStyle {
      padding: edges(0.0, 8.0, 0.0, 8.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![row(&names, chosen, key, size)]))
}

/// The same for anything else, `chosen` is the position in `names`.
pub(super) fn choices(names: &[&str], chosen: Option<usize>, key: u32) -> Ui {
   row(names, chosen, key, &NORMAL)
}

/// How much space there is in and between them.
struct Size {
   text:    f32,
   padding: f32,
   gap:     f32,
}

const NORMAL: Size = Size {
   text:    13.0,
   padding: 11.0,
   gap:     6.0,
};
const SMALL: Size = Size {
   text:    12.0,
   padding: 7.0,
   gap:     4.0,
};

fn row(names: &[&str], chosen: Option<usize>, key: u32, size: &Size) -> Ui {
   let chip = |(index, name): (usize, &&str)| {
      let is_chosen = chosen == Some(index);
      let look = ElementStyle {
         align_items: Some(AlignVal::Center),
         height: px(HEIGHT),
         padding: edges(0.0, size.padding, 0.0, size.padding),
         corner_radii: round(HEIGHT / 2.0),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      let color = if is_chosen { DARK } else { UiColor::Strong };
      boxed(Panel {
         press: Some(UiAction::new(key, index as u64)),
         ground: Some(if is_chosen { (WHITE, 1.0) } else { (UiColor::Muted, ground::CHOSEN) }),
         ..panel(look, vec![words(say(name), Font { size: size.text, ..Font::BUTTON }, 100.0, color)])
      })
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(size.gap),
      height: px(ROW),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, names.iter().enumerate().map(chip).collect()))
}
