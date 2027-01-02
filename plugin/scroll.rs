//! Scrolls the lists of the big player. Discord can scroll as well, but it
//! doesn't tell us how far, and then neither the keyboard nor a scrollbar works.
//!
//! The mouse tells us how large a list is on the screen. Until it has moved once
//! Discord scrolls after all.

use std::{
   ops::Range,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
   time::{
      Duration,
      Instant,
   },
};

use super::{
   dragging,
   library,
   resizing,
   worker,
};

// Which list it is.
pub(super) const LISTS: usize = 0;
pub(super) const SONGS: usize = 1;
pub(super) const PICKER: usize = 2;
/// The right side.
pub(super) const SIDE: usize = 3;
/// The recent searches, they lie over the other ones.
pub(super) const RECENT: usize = 4;
/// Not a list, this is the bar of the song.
pub(super) const BAR: usize = 5;
/// The folders and the sounds of the soundboard.
pub(crate) const BOARD_LISTS: usize = 6;
pub(crate) const BOARD_SOUNDS: usize = 7;
/// The whole window, while something is dragged in it.
pub(super) const WHOLE: usize = 8;
/// The volume in the big player, for the mouse wheel.
pub(super) const VOLUME: usize = 9;
/// The presets and the text fields of Better CustomRPC.
pub(crate) const RPC_PRESETS: usize = 10;
pub(crate) const RPC_FIELDS: usize = 11;
const COUNT: usize = 12;

/// For one step of the mouse wheel.
const WHEEL: f32 = 100.0;
/// The scrollbar sends its position in this many steps.
pub(super) const BAR_STEPS: u64 = 10_000;
/// The lyrics don't move by themselves for this long after somebody scrolled.
const HANDS_OFF: Duration = Duration::from_secs(4);
/// The time next to the mouse changes in this many steps along the bar.
const POINTS: f32 = 400.0;
/// The same for the cards on the home page.
const ACROSS: f32 = 40.0;

/// All lengths are before Discord's zoom, only `size` and `mouse` are in pixels.
struct Area {
   /// Starts at the top again if that's something new.
   name:   String,
   offset: f32,
   /// Where each row ends.
   ends:   Vec<f32>,
   /// Width and height on the screen.
   size:   Option<[f32; 2]>,
   /// How far the mouse is below the top, `None` if it's somewhere else.
   mouse:  Option<f32>,
   /// How far it is from the left, from 0 to 1.
   point:  Option<f32>,
   /// When somebody has scrolled.
   moved:  Option<Instant>,
   /// Where to go as soon as something else is in it.
   next:   Option<f32>,
   zoom:   f32,
}

/// What to draw of a list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Visible {
   pub(super) offset:  f32,
   pub(super) height:  f32,
   /// Height of all rows together.
   pub(super) content: f32,
   /// The row that the mouse is on.
   pub(super) hovered: Option<usize>,
}

static AREAS: Mutex<[Area; COUNT]> = Mutex::new([const { Area::new() }; COUNT]);
/// Width and height of Discord's window in pixels.
static WINDOW: Mutex<Option<[f32; 2]>> = Mutex::new(None);

fn areas() -> MutexGuard<'static, [Area; COUNT]> {
   AREAS.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Area {
   const fn new() -> Self {
      Self {
         name:   String::new(),
         offset: 0.0,
         ends:   Vec::new(),
         size:   None,
         mouse:  None,
         point:  None,
         moved:  None,
         next:   None,
         zoom:   1.0,
      }
   }

   fn content(&self) -> f32 {
      self.ends.last().copied().unwrap_or(0.0)
   }

   fn height(&self) -> Option<f32> {
      Some(self.size?[1] / self.zoom)
   }

   /// The largest possible offset.
   fn end(&self) -> f32 {
      (self.content() - self.height().unwrap_or(0.0)).max(0.0)
   }

   /// Somebody wants to see another part.
   fn move_to(&mut self, offset: f32) {
      self.scroll_to(offset);
      self.moved = Some(Instant::now());
   }

   /// Puts this row into the middle, unless somebody is looking at another one.
   fn center(&mut self, row: usize) {
      let is_free = self.moved.is_none_or(|moved| moved.elapsed() > HANDS_OFF);
      let ends = self.ends.get(row).zip(self.height()).filter(|_| is_free);
      if let Some((&end, height)) = ends {
         let top = row.checked_sub(1).map_or(0.0, |above| self.ends[above]);
         self.scroll_to(top.midpoint(end) - height / 2.0);
      }
   }

   fn scroll_to(&mut self, offset: f32) {
      self.offset = offset.clamp(0.0, self.end());
   }

   fn hovered(&self) -> Option<usize> {
      let y = self.mouse? / self.zoom + self.offset;
      let row = self.ends.partition_point(|&end| end <= y);
      (row < self.ends.len()).then_some(row)
   }

   /// The row below the closest gap between two of them.
   fn gap(&self) -> Option<usize> {
      let y = self.mouse? / self.zoom + self.offset;
      let row = self.ends.partition_point(|&end| end <= y);
      let top = row.checked_sub(1).map_or(0.0, |above| self.ends[above]);
      let is_lower_half = self.ends.get(row).is_some_and(|&end| y > top.midpoint(end));
      Some(row + usize::from(is_lower_half))
   }

   fn in_sight(&self) -> Option<Range<usize>> {
      let bottom = self.offset + self.height()?;
      let first = self.ends.partition_point(|&end| end <= self.offset);
      Some(first..self.ends.partition_point(|&end| end < bottom) + 1)
   }
}

/// Has to be called for every frame. `None` means that Discord has to scroll. The
/// row `center` stays in the middle.
pub(super) fn visible(
   area: usize,
   name: &str,
   heights: impl Iterator<Item = f32>,
   center: Option<usize>,
) -> Option<Visible> {
   let mut areas = areas();
   let area = &mut areas[area];
   if area.name != name {
      name.clone_into(&mut area.name);
      area.offset = 0.0;
      area.moved = None;
      // Until the songs are there nothing can be scrolled.
      area.next = area.next.filter(|_| area.height().is_some());
   }
   area.ends.clear();
   area.ends.extend(heights.scan(0.0, |end, height| {
      *end += height;
      Some(*end)
   }));
   let height = area.height()?;
   let offset = area.next.take().unwrap_or(area.offset);
   area.scroll_to(offset);
   if let Some(row) = center {
      area.center(row);
   }
   Some(Visible {
      offset: area.offset,
      height,
      content: area.content(),
      hovered: area.hovered(),
   })
}

/// The mouse has moved. `mouse` is its position in the list, `width` how wide
/// the list would be without zoom, or 0 if that depends on the window.
#[cfg_attr(test, allow(dead_code))]
pub(crate) fn on_mouse(index: usize, size: [f32; 2], mouse: Option<[f32; 2]>, width: f32) {
   let is_covered = matches!(index, LISTS | SONGS | SIDE) && library::covers_lists();
   let mouse = mouse.filter(|_| !is_covered);
   let is_dragging = dragging::held().is_some();
   let mut areas = areas();
   if width > 0.0 {
      areas.iter_mut().for_each(|area| area.zoom = size[0] / width);
   }
   let Some(area) = areas.get_mut(index) else {
      return;
   };
   let look = |area: &Area| {
      let steps = match index {
         BAR => POINTS,
         SONGS => ACROSS,
         _ => 1.0,
      };
      let gap = area.gap().filter(|_| index == SONGS && is_dragging);
      (area.size, area.hovered(), gap, area.point.map(|point| (point * steps) as u32))
   };
   let before = look(area);
   area.size = Some(size);
   area.mouse = mouse.map(|[_, y]| y);
   area.point = mouse.map(|[x, _]| (x / size[0].max(1.0)).clamp(0.0, 1.0));
   let has_changed = before != look(area);
   drop(areas);
   let is_wider = index == WHOLE && resizing::follow();
   if has_changed || is_wider {
      worker::redraw(true);
   }
}

/// Discord is about to draw its window with this size.
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))]
pub(crate) fn on_window(size: [f32; 2]) {
   *WINDOW.lock().unwrap_or_else(PoisonError::into_inner) = Some(size);
}

/// Width and height of Discord's window before zoom, `None` if we don't know.
pub(crate) fn window() -> Option<[f32; 2]> {
   let size = (*WINDOW.lock().unwrap_or_else(PoisonError::into_inner))?;
   let zoom = areas()[LISTS].zoom;
   Some(size.map(|side| side / zoom))
}

pub(super) fn zoom() -> f32 {
   areas()[LISTS].zoom
}

/// How far the mouse is along the bar of the song, `None` if it's not there.
pub(super) fn pointer() -> Option<f32> {
   areas()[BAR].point
}

/// The same for the songs in the middle.
pub(super) fn across() -> Option<f32> {
   areas()[SONGS].point
}

/// How far something is scrolled.
pub(super) fn offset(area: usize) -> f32 {
   areas()[area].offset
}

/// It was that far the last time it was there, so it should be again. Has to be called
/// before the next frame.
pub(super) fn come_back(area: usize, offset: f32) {
   areas()[area].next = Some(offset);
}

/// Position of the mouse in this area before zoom, `None` if it's not there.
pub(super) fn place_in(area: usize) -> Option<[f32; 2]> {
   let areas = areas();
   let area = &areas[area];
   Some([area.point? * area.size?[0] / area.zoom, area.mouse? / area.zoom])
}

/// How wide it is on the screen before zoom.
pub(super) fn width(area: usize) -> Option<f32> {
   let areas = areas();
   Some(areas[area].size?[0] / areas[area].zoom)
}

/// Whether the mouse is anywhere on it.
pub(super) fn is_on(area: usize) -> bool {
   areas()[area].mouse.is_some()
}

/// The row that the mouse is on.
pub(super) fn hovered(area: usize) -> Option<usize> {
   areas()[area].hovered()
}

/// The row that something would be in front of if it was dropped at the mouse. That can
/// be one more than there are.
pub(super) fn gap(area: usize) -> Option<usize> {
   areas()[area].gap()
}

/// Which rows can be seen, `None` if we don't know the size of the list yet.
pub(super) fn rows_in_sight(area: usize) -> Option<Range<usize>> {
   areas()[area].in_sight()
}

/// Other lists are shown now, so the mouse isn't on any of them until it moves.
pub(crate) fn leave() {
   areas().iter_mut().for_each(|area| area.mouse = None);
}

/// Whether we know the size of the lists already. The small player can only open the
/// one with your playlists.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(super) fn is_ready() -> bool {
   let areas = areas();
   areas[LISTS].size.is_some() || areas[PICKER].size.is_some()
}

/// Scrolls what is under the mouse, up if `steps` is positive.
pub(super) fn on_wheel(steps: f32, is_picking: bool) {
   let is_covered = library::covers_lists();
   let candidates: &[usize] = match (is_picking, is_covered) {
      (true, _) => &[PICKER],
      (false, true) => &[RECENT],
      (false, false) => &[LISTS, SONGS, SIDE],
   };
   scroll_one_of(candidates, steps);
}

/// The same while the soundboard or Better CustomRPC is open, `lists` are the ones in there.
/// Returns whether we know them already.
pub(super) fn on_other_wheel(lists: &[usize], steps: f32) -> bool {
   if !knows(lists) {
      return false;
   }
   scroll_one_of(lists, steps);
   worker::redraw(true);
   true
}

/// Whether we know the size of these lists, the first one is enough.
pub(super) fn knows(lists: &[usize]) -> bool {
   lists.first().is_some_and(|list| areas()[*list].size.is_some())
}

fn scroll_one_of(candidates: &[usize], steps: f32) {
   let mut areas = areas();
   let below_mouse = candidates.iter().find(|&&area| areas[area].mouse.is_some());
   if let Some(&area) = below_mouse {
      let offset = areas[area].offset - steps * WHEEL;
      areas[area].move_to(offset);
   }
}

/// The scrollbar was dragged to `position`, see [`BAR_STEPS`].
pub(crate) fn on_bar(area: usize, position: u64) {
   let mut areas = areas();
   if let Some(area) = areas.get_mut(area) {
      let offset = area.end() * position as f32 / BAR_STEPS as f32;
      area.move_to(offset);
   }
}

/// Scrolls as little as possible so that this row can be seen.
pub(super) fn reveal(area: usize, row: usize) {
   let mut areas = areas();
   let area = &mut areas[area];
   let (Some(height), Some(&bottom)) = (area.height(), area.ends.get(row)) else {
      return;
   };
   let top = row.checked_sub(1).map_or(0.0, |above| area.ends[above]);
   area.move_to(area.offset.min(top).max(bottom - height));
}

/// Whether the end is close, so the next songs should be loaded.
pub(super) fn is_near_end(area: usize) -> bool {
   let areas = areas();
   let area = &areas[area];
   area.height().is_some_and(|height| area.offset + 2.0 * height > area.end())
}

/// The window is closed, next time it can have another size.
pub(crate) fn forget() {
   for area in &mut *areas() {
      *area = Area {
         zoom: area.zoom,
         ..Area::new()
      };
   }
}

#[cfg(test)]
#[path = "scroll_tests.rs"]
mod tests;
