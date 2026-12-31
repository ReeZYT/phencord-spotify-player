//! A list that scrolls, with a scrollbar if not everything fits. `scroll` knows
//! how far it is.

use phencord_themes::{
   EdgeLengths,
   ElementStyle,
   FlexDir,
   OverflowVal,
   PositionVal,
};

use super::{
   super::{
      super::{
         parts::{
            Area,
            Drag,
            Panel,
         },
         scroll::{
            self,
            Visible,
         },
      },
      SCROLL,
      style::{
         FULL,
         ZERO,
         boxed,
         edges,
         panel,
         px,
         round,
      },
   },
   Scene,
   room::MARGIN,
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

const BAR: f32 = 6.0;
const SHORTEST_BAR: f32 = 32.0;

pub(crate) struct Row<'a> {
   height: f32,
   /// Its argument is whether the mouse is on it.
   draw:   Box<dyn Fn(bool) -> Ui + 'a>,
}

impl<'a> Row<'a> {
   pub(crate) fn new(height: f32, draw: impl Fn(bool) -> Ui + 'a) -> Self {
      Self {
         height,
         draw: Box::new(draw),
      }
   }

   pub(super) const fn height(&self) -> f32 {
      self.height
   }

   fn boxed(&self, is_hovered: bool) -> Ui {
      let look = ElementStyle {
         width: FULL,
         height: px(self.height),
         flex_shrink: Some(0.0),
         ..ElementStyle::default()
      };
      boxed(panel(look, vec![(self.draw)(is_hovered)]))
   }
}

/// `width` is how wide it is, or 0 if that depends on the window. It scrolls back
/// to the top if `name` changes.
pub(super) fn scroller(scene: &Scene<'_>, index: usize, width: f32, name: &str, rows: &[Row<'_>]) -> Ui {
   scroller_at(scene, index, width, name, rows, None)
}

/// The same for a list that isn't in the big player.
pub(crate) fn any_scroller(index: usize, width: f32, name: &str, rows: &[Row<'_>]) -> Ui {
   draw(false, index, width, name, rows, None)
}

/// The same, but it keeps the row `center` in the middle.
pub(super) fn scroller_at(
   scene: &Scene<'_>,
   index: usize,
   width: f32,
   name: &str,
   rows: &[Row<'_>],
   center: Option<usize>,
) -> Ui {
   draw(scene.all_rows, index, width, name, rows, center)
}

fn draw(all_rows: bool, index: usize, width: f32, name: &str, rows: &[Row<'_>], center: Option<usize>) -> Ui {
   let visible = scroll::visible(index, name, rows.iter().map(|row| row.height), center);
   let area = Some(Area { index, width });
   let outside = ElementStyle {
      position: Some(PositionVal::Relative),
      flex_direction: Some(FlexDir::Column),
      flex_grow: Some(1.0),
      flex_shrink: Some(1.0),
      min_height: ZERO,
      width: FULL,
      overflow_x: Some(OverflowVal::Hidden),
      overflow_y: Some(OverflowVal::Hidden),
      ..ElementStyle::default()
   };
   let Some(visible) = visible.filter(|_| !all_rows) else {
      let look = ElementStyle {
         padding: edges(0.0, MARGIN, 0.0, MARGIN),
         ..outside
      };
      return boxed(Panel {
         scroll: Some(name.to_owned()),
         area,
         ..panel(look, rows.iter().map(|row| row.boxed(false)).collect())
      });
   };

   let mut top = 0.0;
   let mut first_top = None;
   let mut shown = Vec::new();
   for (position, row) in rows.iter().enumerate() {
      let bottom = top + row.height;
      if bottom > visible.offset && top < visible.offset + visible.height {
         first_top.get_or_insert(top);
         shown.push(row.boxed(visible.hovered == Some(position)));
      }
      top = bottom;
   }
   let column = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top:    px(first_top.unwrap_or(0.0) - visible.offset),
         left:   px(MARGIN),
         right:  px(MARGIN),
         bottom: None,
      },
      flex_direction: Some(FlexDir::Column),
      ..ElementStyle::default()
   };
   let mut parts = vec![boxed(panel(column, shown))];
   if visible.content > visible.height {
      parts.push(bar(index, visible));
   }
   boxed(Panel {
      area,
      ..panel(outside, parts)
   })
}

fn bar(index: usize, visible: Visible) -> Ui {
   let length = (visible.height * visible.height / visible.content).max(SHORTEST_BAR).min(visible.height);
   let way = visible.offset / (visible.content - visible.height);
   let knob = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top: px((visible.height - length) * way),
         right: px(1.0),
         ..EdgeLengths::default()
      },
      width: px(BAR),
      height: px(length),
      corner_radii: round(BAR / 2.0),
      ..ElementStyle::default()
   };
   let knob = Panel {
      ground: Some((UiColor::Muted, 0.45)),
      ..panel(knob, Vec::new())
   };
   let look = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top:    ZERO,
         right:  ZERO,
         bottom: ZERO,
         left:   None,
      },
      width: px(MARGIN),
      ..ElementStyle::default()
   };
   boxed(Panel {
      drag: Some(Drag {
         key:         SCROLL + index as u32,
         knob:        length / visible.height,
         is_vertical: true,
         end:         None,
      }),
      ..panel(look, vec![boxed(knob)])
   })
}
