use super::*;

fn area(rows: usize) -> Area {
   Area {
      ends: (1..=rows).map(|row| row as f32 * 50.0).collect(),
      size: Some([200.0, 400.0]),
      zoom: 2.0,
      ..Area::new()
   }
}

#[test]
fn only_scrolls_if_something_does_not_fit() {
   let mut small = area(4);
   small.scroll_to(70.0);
   assert_eq!((small.height(), small.offset), (Some(200.0), 0.0));
   let mut large = area(10);
   large.scroll_to(900.0);
   assert_eq!(large.offset, 300.0);
}

#[test]
fn keeps_a_row_in_the_middle_until_somebody_scrolls() {
   let mut area = area(10);
   area.center(5);
   assert_eq!(area.offset, 175.0);
   area.center(0);
   assert_eq!(area.offset, 0.0);
   area.move_to(60.0);
   area.center(5);
   assert_eq!(area.offset, 60.0);
}

#[test]
fn knows_the_row_below_the_mouse() {
   let mut area = area(10);
   area.mouse = Some(30.0);
   assert_eq!(area.hovered(), Some(0));
   area.scroll_to(100.0);
   assert_eq!(area.hovered(), Some(2));
   area.mouse = None;
   assert_eq!(area.hovered(), None);
}

#[test]
fn knows_the_closest_gap() {
   let mut area = area(10);
   let mut gap = |mouse| {
      area.mouse = Some(mouse);
      area.gap()
   };
   // Every row is 100 pixels high.
   assert_eq!([gap(40.0), gap(60.0), gap(140.0), gap(160.0)], [0, 1, 1, 2].map(Some));
   area.scroll_to(300.0);
   assert_eq!(area.in_sight(), Some(6..10));
   area.mouse = Some(399.0);
   assert_eq!(area.gap(), Some(10));
   area.mouse = None;
   assert_eq!(area.gap(), None);
}
