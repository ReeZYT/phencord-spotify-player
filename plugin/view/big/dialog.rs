//! The windows for a whole playlist: its menu, the ways to sort it, and the question
//! whether to delete it.

use phencord_themes::{
   AlignVal,
   ElementStyle,
   FlexDir,
};

use super::{
   super::{
      super::{
         language::say_with,
         library::{
            self,
            Details,
            Dialog,
            Kind,
            List,
            ListChoice,
            OwnSort,
            SortBy,
            Step,
         },
         parts::{
            Glyph,
            Layer,
            Panel,
         },
         preferences,
      },
      ABOUT,
      CHOOSE_LIST,
      CLEAR,
      CLOSE_MENU,
      CONFIRM,
      COVER,
      DELETE,
      DETAILS,
      OWN_SORT_BY,
      RENAME,
      SAVE_DETAILS,
      SORT_BY,
      VISIBILITY,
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
         WHITE,
         radius,
      },
   },
   Scene,
   chips::choices,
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
      list_cover,
      words,
   },
   search::{
      Field,
      field,
      typing_in,
   },
   states::{
      button,
      paragraph,
   },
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
      Step::SortOwn => sort_own(),
      Step::Menu => menu(scene, &dialog.list),
      Step::Details(details) => change(scene, &dialog.list, details),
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

fn menu(scene: &Scene<'_>, list: &List) -> Ui {
   let shelf = scene.shelf;
   let is_kept = shelf.is_kept(list);
   let is_followed = matches!(list.kind, Kind::Artist | Kind::Show);
   let row = |(option, index): (ListChoice, u64)| {
      let (glyph, text) = match option {
         ListChoice::Play => (Glyph::Play, "Play"),
         ListChoice::Queue => (Glyph::Queue, "Add to queue"),
         ListChoice::Keep => {
            match (is_kept, is_followed) {
               (None, _) => (Glyph::HeartLine, "Loading"),
               (Some(true), true) => (Glyph::Heart, "Stop following"),
               (Some(true), false) => (Glyph::Heart, "Remove from your library"),
               (Some(false), true) => (Glyph::HeartLine, "Follow"),
               (Some(false), false) => (Glyph::HeartLine, "Save to your library"),
            }
         },
         ListChoice::Pin if shelf.is_pinned(list) => (Glyph::Pin, "Unpin"),
         ListChoice::Pin => (Glyph::Pin, "Pin to the top"),
         ListChoice::Rename => (Glyph::Pencil, "Rename"),
         ListChoice::Details => (Glyph::Picture, "Edit cover and description"),
         ListChoice::Copy => (Glyph::Link, "Copy link"),
         ListChoice::Delete => (Glyph::Trash, "Delete"),
      };
      let press = match option {
         ListChoice::Rename => UiAction::new(RENAME, 0),
         ListChoice::Details => UiAction::new(DETAILS, 0),
         ListChoice::Delete => UiAction::new(DELETE, 0),
         _ => UiAction::new(CHOOSE_LIST, index),
      };
      let (color, icon_color) = match option {
         ListChoice::Delete => (RED, RED),
         ListChoice::Keep if is_kept == Some(true) => (UiColor::Strong, GREEN),
         _ => (UiColor::Strong, UiColor::Muted),
      };
      choice(icon(glyph, 16.0, icon_color), text, color, press, Vec::new())
   };
   let choices = ListChoice::ALL.into_iter().zip(0..).filter(|(choice, _)| shelf.has_list_choice(list, *choice));
   window(choices.map(row).collect())
}

fn sort_own() -> Ui {
   let chosen = preferences::current().own_sort;
   let row = |(sort, index): (OwnSort, u64)| {
      let text = match sort {
         OwnSort::Spotify => "Order from Spotify",
         OwnSort::Played => "Recently played",
         OwnSort::Name => "Name",
         OwnSort::Creator => "Creator",
      };
      let (sign, color) = if sort == chosen {
         (icon(Glyph::CheckCircle, 16.0, GREEN), GREEN)
      } else {
         (icon(Glyph::Circle, 16.0, UiColor::Muted), UiColor::Strong)
      };
      choice(sign, text, color, UiAction::new(OWN_SORT_BY, index), Vec::new())
   };
   window(OwnSort::ALL.into_iter().zip(0..).map(row).collect())
}

const ABOUT_FIELD: Field = Field {
   hint:   "Describe your playlist",
   glyph:  Glyph::Pencil,
   height: 36.0,
   focus:  ABOUT,
   clear:  CLEAR,
};

/// The cover, who can see the playlist, and what it's about.
fn change(scene: &Scene<'_>, list: &List, details: &Details) -> Ui {
   const SIDE: f32 = 96.0;
   let width = WIDTH - SIDE - 48.0;
   let cover = Panel {
      press: Some(UiAction::new(COVER, 0)),
      ..panel(ElementStyle::default(), vec![list_cover(scene.shelf, list, SIDE)])
   };
   let lines = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      row_gap: px(4.0),
      ..ElementStyle::default()
   };
   let lines = boxed(panel(lines, vec![
      words(list.title(), Font::TITLE, width, UiColor::Strong),
      choices(&["Private", "Public"], Some(usize::from(details.is_public)), VISIBILITY),
      button("Choose a cover", UiAction::new(COVER, 0)),
   ]));
   let top = ElementStyle {
      align_items: Some(AlignVal::Center),
      column_gap: px(14.0),
      ..ElementStyle::default()
   };
   let typing = typing_in(scene, library::Field::About, &details.about);
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      row_gap: px(12.0),
      margin: edges(2.0, 8.0, 6.0, 8.0),
      ..ElementStyle::default()
   };
   let content = boxed(panel(look, vec![boxed(panel(top, vec![boxed(cover), lines])), field(&typing, &ABOUT_FIELD)]));
   question("Edit playlist", content, Some(("Save", SAVE_DETAILS, WHITE)))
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
