//! Finds what can be chosen in a finished layout, and shows what is chosen.

use phencord_themes::{
   EdgeLengths,
   ElementStyle,
   LengthVal,
   PositionVal,
};

use super::super::{
   parts::{
      Layer,
      Panel,
      Part,
   },
   view,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

fn panel_of(ui: &Ui) -> Option<&Panel> {
   match ui {
      Ui::SpotifyPart(part) => {
         match &**part {
            Part::Panel(panel) => Some(panel),
            _ => None,
         }
      },
      _ => None,
   }
}

/// Everything that can be clicked, in the order it's drawn.
pub(super) fn collect(ui: &Ui, stops: &mut Vec<UiAction>) {
   stops.extend(own_action(ui));
   let Some(panel) = panel_of(ui).filter(|panel| bar_in(panel).is_none()) else {
      return;
   };
   for child in in_front(&panel.children) {
      collect(child, stops);
   }
}

/// While the picker is open nothing behind it can be chosen.
fn in_front(children: &[Ui]) -> &[Ui] {
   let is_cover = |child| panel_of(child).is_some_and(|panel| panel.layer == Some(Layer::Clear));
   let first = children.iter().position(is_cover).unwrap_or(0);
   &children[first..]
}

/// What a click on this element does, if it isn't only on something in it.
fn own_action(ui: &Ui) -> Option<UiAction> {
   match ui {
      Ui::IconButton { action, .. } => Some(*action),
      Ui::SpotifyPart(part) => {
         match &**part {
            Part::GlyphButton(button) => Some(button.action),
            // The dark area around the window isn't a button.
            Part::Panel(panel) => bar_in(panel).or(panel.press.filter(|_| panel.layer.is_none() && !panel.is_link)),
            _ => None,
         }
      },
      _ => None,
   }
}

/// The bar of the song has many areas to click, but it's only one stop.
fn bar_in(panel: &Panel) -> Option<UiAction> {
   let area = panel.children.first().and_then(panel_of).and_then(|area| area.press);
   let area = area.map(|press| press.key).filter(|&key| key == view::SEEK);
   // The edges between the lists need a mouse.
   let drag = panel.drag.map(|drag| drag.key);
   let drag = drag.filter(|key| !matches!(*key, view::RESIZE_LISTS | view::RESIZE_SIDE | view::GRAB));
   let key = area.or(drag)?;
   Some(UiAction::new(key, 0))
}

fn has(ui: &Ui, action: UiAction) -> bool {
   own_action(ui) == Some(action)
      || panel_of(ui).is_some_and(|panel| panel.children.iter().any(|child| has(child, action)))
}

/// The list and the row in it that has this button.
pub(super) fn row_of(ui: &Ui, action: UiAction) -> Option<(usize, usize)> {
   let panel = panel_of(ui)?;
   match panel.area {
      Some(area) => {
         let row = panel.children.iter().position(|row| has(row, action))?;
         Some((area.index, row))
      },
      None => in_front(&panel.children).iter().find_map(|child| row_of(child, action)),
   }
}

/// Puts a line around this button.
pub(super) fn ring(mut ui: Ui, action: UiAction) -> Ui {
   if own_action(&ui) == Some(action) {
      return match ui {
         Ui::SpotifyPart(mut part) => {
            if let Part::Panel(panel) = &mut *part {
               panel.children.push(line_around(panel.look.clone()));
               return Ui::SpotifyPart(part);
            }
            around(Ui::SpotifyPart(part))
         },
         ui => around(ui),
      };
   }
   if let Ui::SpotifyPart(part) = &mut ui {
      if let Part::Panel(panel) = &mut **part {
         let children = std::mem::take(&mut panel.children).into_iter();
         panel.children = children.map(|child| ring(child, action)).collect();
      }
   }
   ui
}

fn around(ui: Ui) -> Ui {
   let ring = line_around(ElementStyle::default());
   Part::Panel(Panel {
      children: vec![ui, ring],
      ..Panel::default()
   })
   .into()
}

/// It lies on top, so nothing moves because of it.
fn line_around(look: ElementStyle) -> Ui {
   const ZERO: Option<LengthVal> = Some(LengthVal::DevicePx(0.0));
   const LINE: Option<LengthVal> = Some(LengthVal::DevicePx(2.0));
   let look = ElementStyle {
      position: Some(PositionVal::Absolute),
      inset: EdgeLengths {
         top:    ZERO,
         right:  ZERO,
         bottom: ZERO,
         left:   ZERO,
      },
      border_widths: EdgeLengths {
         top:    LINE,
         right:  LINE,
         bottom: LINE,
         left:   LINE,
      },
      corner_radii: look.corner_radii,
      ..ElementStyle::default()
   };
   Part::Panel(Panel {
      look,
      line: Some((UiColor::Strong, 1.0)),
      ..Panel::default()
   })
   .into()
}
