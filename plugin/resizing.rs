//! Makes the left and the right side of the big player wider with the mouse. The edges
//! between them can be dragged.

use std::sync::{
   Mutex,
   MutexGuard,
   PoisonError,
};

use super::{
   preferences,
   scroll,
   view,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Edge {
   /// Between your lists and the songs.
   Lists,
   /// Between the songs and the right side.
   Side,
}

static HELD: Mutex<Option<Edge>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<Edge>> {
   HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The edge that is held right now.
pub(super) fn held() -> Option<Edge> {
   *lock()
}

pub(super) fn start(edge: Edge) {
   *lock() = Some(edge);
}

pub(super) fn end() {
   *lock() = None;
}

/// The mouse has moved. Returns whether something is wider or narrower now.
pub(super) fn follow() -> bool {
   let Some((edge, ([x, _], width))) = held().zip(scroll::place_in(scroll::WHOLE).zip(scroll::width(scroll::WHOLE)))
   else {
      return false;
   };
   let before = preferences::current().widths;
   preferences::change(|preferences| {
      let half = view::GAP_BETWEEN / 2.0;
      match edge {
         Edge::Lists => preferences.widths.lists = x - half,
         Edge::Side => preferences.widths.side = width - x - half,
      }
   });
   before != preferences::current().widths
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn the_edges_follow_the_mouse() {
      let _lock = super::super::tests::lock();
      let before = preferences::current().widths;
      let mouse = |x: f32| scroll::on_mouse(scroll::WHOLE, [1180.0, 600.0], Some([x, 300.0]), 0.0);
      start(Edge::Lists);
      mouse(354.0);
      assert_eq!(preferences::current().widths.lists, 350.0);
      mouse(20.0);
      assert_eq!(preferences::current().widths.lists, 220.0, "the names have to fit");
      end();
      mouse(354.0);
      assert_eq!(preferences::current().widths.lists, 220.0);
      start(Edge::Side);
      mouse(776.0);
      assert_eq!(preferences::current().widths.side, 400.0);
      end();
      preferences::change(|preferences| preferences.widths = before);
      scroll::forget();
   }
}
