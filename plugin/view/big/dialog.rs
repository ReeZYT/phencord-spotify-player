//! The windows for a whole playlist: its menu, the ways to sort it, and the question
//! whether to delete it.

use phencord_themes::{
   ElementStyle,
   FlexDir,
};

use super::{
   super::{
      super::{
         language::say_with,
         library::{
            Dialog,
            SortBy,
            Step,
         },
         parts::{
            Glyph,
            Layer,
            Panel,
         },
      },
      CLOSE_MENU,
      CONFIRM,
      DELETE,
      RENAME,
      SORT_BY,
      style::{
         boxed,
         edges,
         panel,
         px,
         round,
      },
      tokens::{
         Font,
         GREEN,
         RED,
         radius,
      },
   },
   Scene,
   menu::{
      choice,
      window,
   },
   picker::{
      at_corner,
      footer,
      small_heading,
   },
   pieces::{
      icon,
      line_around,
      words,
   },
   states::paragraph,
   tools,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const WIDTH: f32 = 340.0;

pub(super) fn dialog(scene: &Scene<'_>, dialog: &Dialog) -> [Ui; 2] {
   let content = match &dialog.step {
      Step::Sort => sort(scene),
      Step::Menu => menu(),
      Step::Delete => {
         let width = WIDTH - 32.0;
         let look = ElementStyle {
            flex_direction: Some(FlexDir::Column),
            row_gap: px(6.0),
            margin: edges(2.0, 8.0, 6.0, 8.0),
            ..ElementStyle::default()
         };
         let text = boxed(panel(look, vec![
            words(&say_with("Delete \"{}\"?", dialog.list.title()), Font::TITLE, width, UiColor::Strong),
            paragraph("You can bring it back on spotify.com for 90 days", Font::SMALL, width, UiColor::Muted),
         ]));
         question("Delete playlist", text, Some(("Delete", CONFIRM, RED)))
      },
   };
   at_corner(dialog.corner, CLOSE_MENU, content)
}

fn menu() -> Ui {
   let rename = icon(Glyph::Pencil, 16.0, UiColor::Muted);
   window(vec![
      choice(rename, "Rename", UiColor::Strong, UiAction::new(RENAME, 0), Vec::new()),
      choice(icon(Glyph::Trash, 16.0, RED), "Delete", RED, UiAction::new(DELETE, 0), Vec::new()),
   ])
}

/// The chosen one has an arrow, another click on it turns that around.
fn sort(scene: &Scene<'_>) -> Ui {
   let order = &scene.shelf.order;
   let row = |(by, index): (SortBy, u64)| {
      let is_chosen = order.by == by;
      let color = if is_chosen { GREEN } else { UiColor::Strong };
      let sign = if is_chosen { icon(Glyph::CheckCircle, 16.0, GREEN) } else { icon(Glyph::Circle, 16.0, UiColor::Muted) };
      let arrow = tools::arrow(by, order.is_reversed).filter(|_| is_chosen);
      let arrow = arrow.map(|glyph| icon(glyph, 14.0, GREEN));
      choice(sign, tools::name(by), color, UiAction::new(SORT_BY, index), arrow.into_iter().collect())
   };
   window(SortBy::ALL.into_iter().zip(0..).map(row).collect())
}

fn question(title: &str, content: Ui, done: Option<(&str, u32, UiColor)>) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      width: px(WIDTH),
      padding: edges(6.0, 6.0, 0.0, 6.0),
      corner_radii: round(radius::PANE),
      border_widths: line_around(),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(Panel {
      layer: Some(Layer::Window),
      ..panel(look, vec![small_heading(title), content, footer(done)])
   })
}
