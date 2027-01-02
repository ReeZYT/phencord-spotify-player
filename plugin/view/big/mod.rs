//! The big player, a window over the rest of Discord. It looks a lot like Spotify.
//!
//! ```text
//!         home | search field         profile, close
//! library    | the home page, or a list:      | the song that plays,
//!            | cover, name, play button       | lyrics, queue, friends
//!            | number, song, album, length    | or info
//!            | ...                            |
//! cover, title, plus | buttons, bar | open the right side, volume
//! ```
//!
//! `room` decides what fits next to each other. Colors, sizes and fonts are in
//! `view::tokens`.

mod artist;
mod best;
mod chips;
mod devices;
mod dialog;
mod head;
mod home;
mod lists;
mod menu;
mod picker;
mod pieces;
mod playing;
mod podcast;
mod profile;
mod recent;
mod room;
mod rows;
mod scroller;
mod search;
mod shortcuts;
mod side;
mod songs;
mod states;
mod tools;

use phencord_themes::{
   AlignVal,
   EdgeLengths,
   ElementStyle,
   FlexDir,
   JustifyVal,
   LengthVal,
   OverflowVal,
   PositionVal,
};
pub(super) use devices::tooltip as devices_tooltip;
pub(in super::super) use menu::{
   WIDTH as MENU_WIDTH,
   height as menu_height,
};
pub(in super::super) use room::{
   Opened,
   Room,
};
pub(in super::super) use search::Typing;
pub(crate) use menu::{
   choice,
   height as height_of_menu,
   window as small_window,
};
pub(crate) use picker::{
   at_corner,
   small_heading,
};
pub(crate) use pieces::{
   SMALL_BUTTON,
   centered,
   column,
   ground_of,
   icon,
   line_around,
   plain_row,
   rest,
   round_button,
   small_button,
   words,
};
pub(crate) use room::MARGIN;
pub(crate) use scroller::{
   Row,
   any_scroller,
};
pub(crate) use search::{
   Field,
   Typing as AnyTyping,
   cross,
   field,
   typed,
};
pub(crate) use states::{
   button as line_button,
   empty,
   paragraph,
};

use super::{
   super::{
      dragging,
      language::{
         say,
         say_with,
      },
      library::{
         Item,
         List,
         Shelf,
         Side,
      },
      parts::{
         Area,
         Drag,
         Layer,
         Panel,
      },
      preferences::Widths,
      resizing::{
         self,
         Edge,
      },
      scroll,
      state::NowPlaying,
   },
   CLOSE,
   LEAVE_RECENT,
   RESIZED,
   RESIZE_LISTS,
   RESIZE_SIDE,
   style::{
      FULL,
      ZERO,
      boxed,
      edges,
      panel,
      px,
      round,
   },
   tokens::{
      BETWEEN,
      DARK,
      Font,
      WHITE,
      ground,
      radius,
   },
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const HEIGHT: f32 = 800.0;
/// How far the window moves up while it appears, half of this.
const RISE: f32 = 32.0;
/// The one of Discord's window.
const TITLE_BAR: f32 = 34.0;

/// Everything that decides how the big player looks right now.
pub(in super::super) struct Scene<'a> {
   pub(in super::super) shelf:    &'a Shelf,
   /// The text field that is used right now, see `library::Field`.
   pub(in super::super) typing:   &'a Typing,
   pub(in super::super) now:      Option<&'a NowPlaying>,
   /// Now in ms since 1970.
   pub(in super::super) time:     u64,
   /// Below 1 while it's fading, see `fade`.
   pub(in super::super) progress: f32,
   /// Also draws the rows that can't be seen, the keyboard wants to know them.
   pub(in super::super) all_rows: bool,
   /// Width of Discord's window if we know it.
   pub(in super::super) screen:   Option<f32>,
   /// Whether it's as large as that.
   pub(in super::super) is_full:  bool,
   /// How wide the sides should be.
   pub(in super::super) widths:   Widths,
   pub(in super::super) room:     Room,
}

/// For the arguments see [`Scene`].
pub(in super::super) fn room_for(shelf: &Shelf, screen: Option<f32>, is_full: bool, widths: Widths) -> Room {
   let opened = match shelf.side {
      None => Opened::No,
      Some(Side::Playing) => Opened::IfItFits,
      Some(_) => Opened::Yes,
   };
   Room::new(Room::window(screen, is_full), widths, opened)
}

impl Scene<'_> {
   /// Whether the song that plays could be shown next to the others.
   fn can_show_song(&self) -> bool {
      Room::new(Room::window(self.screen, self.is_full), self.widths, Opened::IfItFits).side > 0.0
   }

   /// Whether the music comes from this list, also if it's paused.
   fn is_source(&self, list: &List) -> bool {
      self.now.is_some_and(|now| self.shelf.is_source(list, now.song()))
   }

   /// The same for a card.
   fn comes_from(&self, item: &Item) -> bool {
      self.now.is_some_and(|now| self.shelf.comes_from(item, now.song()))
   }

   fn is_playing(&self, list: &List) -> bool {
      self.is_source(list) && self.now.is_some_and(|now| now.song().is_playing)
   }
}

pub(in super::super) fn big(scene: &Scene<'_>) -> Ui {
   let progress = scene.progress;
   let opacity = (progress < 1.0).then_some(progress);
   let middle = ElementStyle {
      position: Some(PositionVal::Relative),
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      column_gap: px(BETWEEN),
      min_height: ZERO,
      width: FULL,
      ..ElementStyle::default()
   };
   let mut panes = vec![whole(), lists::lists(scene)];
   if scene.room.songs > 0.0 {
      panes.push(songs::songs(scene));
   }
   panes.extend(side::side(scene));
   panes.extend(edges_of(scene.room));
   if scene.shelf.shows_recent() {
      panes.extend(recent::recent(scene));
   }
   let middle = panel(middle, panes);
   let mut rows = vec![search::top_row(scene), boxed(middle)];
   rows.extend(scene.now.map(|now| playing::playing(scene, now)));
   if dragging::is_held() && scene.shelf.can_add() {
      rows.push(toast(&held(dragging::songs().len())));
   } else {
      rows.extend(scene.shelf.notice.as_ref().map(|notice| toast(&notice.text)));
   }
   let window = ElementStyle {
      position: Some(PositionVal::Relative),
      flex_direction: Some(FlexDir::Column),
      row_gap: px(BETWEEN),
      padding: edges(BETWEEN, BETWEEN, BETWEEN, BETWEEN),
      width: px(room::WIDTH),
      height: px(HEIGHT),
      max_width: Some(LengthVal::Fraction(room::SHARE)),
      max_height: Some(LengthVal::Fraction(0.92)),
      corner_radii: round(radius::WINDOW),
      border_widths: pieces::line_around(),
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      // Comes up a bit while it appears.
      margin: edges((1.0 - progress) * RISE, 0.0, 0.0, 0.0),
      opacity,
      ..ElementStyle::default()
   };
   let window = if scene.is_full {
      ElementStyle {
         width: FULL,
         height: FULL,
         max_width: None,
         max_height: None,
         corner_radii: round(0.0),
         border_widths: EdgeLengths::default(),
         ..window
      }
   } else {
      window
   };
   let window = Panel {
      layer: Some(Layer::Window),
      // The rows at the top and at the bottom are next to the recent searches, too.
      press: scene.shelf.shows_recent().then(|| UiAction::new(LEAVE_RECENT, 0)),
      ..panel(window, rows)
   };
   let shade = ElementStyle {
      opacity,
      ..over_everything()
   };
   let shade = Panel {
      layer: Some(Layer::Shade),
      press: Some(UiAction::new(CLOSE, 0)),
      ..panel(shade, Vec::new())
   };
   let look = ElementStyle {
      align_items: Some(AlignVal::Center),
      justify_content: Some(JustifyVal::Center),
      ..over_everything()
   };
   // Discord's own buttons at the top should still be there.
   let around = ElementStyle {
      padding: edges(if scene.is_full { TITLE_BAR } else { 0.0 }, 0.0, 0.0, 0.0),
      ..look.clone()
   };
   let mut layers = vec![boxed(shade), boxed(panel(around, vec![boxed(window)]))];
   if let Some(picker) = &scene.shelf.picker {
      layers.extend(picker::picker(scene, picker));
   }
   if let Some(menu) = &scene.shelf.menu {
      layers.extend(menu::menu(scene, menu));
   }
   if let Some(dialog) = &scene.shelf.dialog {
      layers.extend(dialog::dialog(scene, dialog));
   }
   if let Some(devices) = &scene.shelf.devices {
      layers.extend(devices::window(devices));
   }
   boxed(panel(look, layers))
}

/// Knows where the mouse is between the top row and the song at the bottom. It listens to
/// the mouse while songs are held, because their row can be scrolled away.
fn whole() -> Ui {
   boxed(Panel {
      area: Some(Area {
         index: scroll::WHOLE,
         width: 0.0,
      }),
      drag: dragging::is_held().then(rows::grabbed),
      ..panel(over_everything(), Vec::new())
   })
}

/// Makes the sides wider, see `resizing`.
fn edges_of(room: Room) -> Vec<Ui> {
   let edge = |edge, key, left, right| {
      let look = ElementStyle {
         position: Some(PositionVal::Absolute),
         inset: EdgeLengths {
            top: ZERO,
            bottom: ZERO,
            left,
            right,
         },
         justify_content: Some(JustifyVal::Center),
         width: px(BETWEEN),
         ..ElementStyle::default()
      };
      let line = ElementStyle {
         width: px(2.0),
         height: FULL,
         ..ElementStyle::default()
      };
      let is_held = resizing::held() == Some(edge);
      let line = Panel {
         ground: is_held.then_some((UiColor::Strong, 0.8)),
         ..panel(line, Vec::new())
      };
      boxed(Panel {
         drag: Some(Drag {
            key,
            knob: 0.0,
            is_vertical: false,
            end: Some(RESIZED),
         }),
         ..panel(look, vec![boxed(line)])
      })
   };
   let mut edges = Vec::new();
   if !room.is_narrow {
      edges.push(edge(Edge::Lists, RESIZE_LISTS, px(room.lists), None));
   }
   if room.side > 0.0 && room.songs > 0.0 {
      edges.push(edge(Edge::Side, RESIZE_SIDE, None, px(room.side)));
   }
   edges
}

/// Where somebody can go with the songs that are held.
fn held(count: usize) -> String {
   if count == 1 {
      say("Drop it on one of your playlists on the left").to_owned()
   } else {
      say_with("Drop the {} songs on one of your playlists on the left", count)
   }
}

/// What the small player has opened, without the big one behind it.
pub(in super::super) fn popup_alone(scene: &Scene<'_>) -> Ui {
   let shelf = scene.shelf;
   let picker = shelf.picker.iter().flat_map(|picker| picker::picker(scene, picker));
   let devices = shelf.devices.iter().flat_map(devices::window);
   boxed(panel(over_everything(), picker.chain(devices).collect()))
}

pub(crate) fn over_everything() -> ElementStyle {
   ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top:    ZERO,
         right:  ZERO,
         bottom: ZERO,
         left:   ZERO,
      },
      width: FULL,
      height: FULL,
      ..ElementStyle::default()
   }
}

/// One of the boxes that the window consists of.
pub(crate) fn pane(look: ElementStyle, children: Vec<Ui>) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      corner_radii: round(radius::PANE),
      min_height: ZERO,
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..look
   };
   boxed(Panel {
      ground: Some((UiColor::Muted, ground::PANE)),
      ..panel(look, children)
   })
}

/// Says what has just happened, above the song at the bottom.
pub(crate) fn toast(text: &str) -> Ui {
   let around = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top:    None,
         right:  ZERO,
         bottom: px(100.0),
         left:   ZERO,
      },
      justify_content: Some(JustifyVal::Center),
      ..ElementStyle::default()
   };
   let look = ElementStyle {
      padding: edges(10.0, 16.0, 10.0, 16.0),
      corner_radii: round(radius::PANE),
      ..ElementStyle::default()
   };
   let toast = Panel {
      ground: Some((WHITE, 1.0)),
      ..panel(look, vec![pieces::words(say(text), Font::BUTTON, 600.0, DARK)])
   };
   boxed(panel(around, vec![boxed(toast)]))
}
