use super::{
   super::parts::{
      Area,
      Layer,
      Panel,
      Part,
   },
   *,
};

fn button(key: u32, arg: u64) -> Ui {
   let panel = Panel {
      press: Some(UiAction::new(key, arg)),
      ..Panel::default()
   };
   Part::Panel(panel).into()
}

fn list(rows: u64) -> Ui {
   let panel = Panel {
      area: Some(Area {
         index: 0,
         width: 0.0,
      }),
      children: (0..rows).map(|row| button(2, row)).collect(),
      ..Panel::default()
   };
   Part::Panel(panel).into()
}

fn window(children: Vec<Ui>) -> Ui {
   let shade = Panel {
      layer: Some(Layer::Shade),
      press: Some(UiAction::new(1, 0)),
      ..Panel::default()
   };
   let window = Panel {
      children: [vec![Part::Panel(shade).into()], children].concat(),
      ..Panel::default()
   };
   Part::Panel(window).into()
}

#[test]
fn tab_goes_around() {
   let mut stops = Vec::new();
   collect(&window(vec![button(1, 0), list(2)]), &mut stops);
   let [close, first, second] = [(1, 0), (2, 0), (2, 1)].map(|(key, arg)| UiAction::new(key, arg));
   assert_eq!(stops, [close, first, second], "without the shade");
   assert_eq!(next(&stops, None, false), Some(close));
   assert_eq!(next(&stops, Some(close), false), Some(first));
   assert_eq!(next(&stops, Some(second), false), Some(close));
   assert_eq!(next(&stops, Some(close), true), Some(second));
   assert_eq!(next(&[], None, true), None);
   assert_eq!(next(&[], None, false), None);

   assert_eq!(neighbor(&stops, Some(first), false), Some(second));
   assert_eq!(neighbor(&stops, Some(second), true), Some(first));
   assert_eq!(neighbor(&stops, Some(second), false), None);
}

#[test]
fn finds_the_row_of_a_button() {
   let ui = window(vec![button(1, 0), list(20)]);
   assert_eq!(row_of(&ui, UiAction::new(2, 12)), Some((0, 12)));
   assert_eq!(row_of(&ui, UiAction::new(1, 0)), None);
}

#[test]
fn nothing_behind_the_picker_can_be_chosen() {
   let cover = Panel {
      layer: Some(Layer::Clear),
      press: Some(UiAction::new(3, 0)),
      ..Panel::default()
   };
   let ui = window(vec![button(1, 0), Part::Panel(cover).into(), button(2, 0)]);
   let mut stops = Vec::new();
   collect(&ui, &mut stops);
   assert_eq!(stops, [UiAction::new(2, 0)]);
}

#[test]
fn a_bar_is_one_stop() {
   let areas = Panel {
      children: (0..100).map(|part| button(view::SEEK, part)).collect(),
      ..Panel::default()
   };
   let ui = window(vec![Part::Panel(areas).into(), button(2, 0)]);
   let mut stops = Vec::new();
   collect(&ui, &mut stops);
   assert_eq!(stops, [UiAction::new(view::SEEK, 0), UiAction::new(2, 0)]);
   assert_ne!(ring(ui.clone(), stops[0]), ui);
}
