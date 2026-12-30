//! The window with your devices, also for the small player.

use phencord_themes::{
   ElementStyle,
   FlexDir,
   JustifyVal,
};

use super::{
   super::{
      super::{
         language::{
            say,
            say_with,
         },
         library::{
            Device,
            DeviceKind,
            Devices,
            Load,
         },
         parts::{
            Glyph,
            Layer,
            Panel,
         },
      },
      CLOSE_MENU,
      MOVE_TO,
      style::{
         ZERO,
         boxed,
         edges,
         panel,
         px,
         round,
      },
      tokens::{
         Font,
         GREEN,
         radius,
      },
   },
   over_everything,
   picker::at_corner,
   pieces::{
      column,
      icon,
      line_around,
      plain_row,
      words,
   },
   states::paragraph,
};
use crate::plugins::api::{
   Ui,
   UiAction,
   UiColor,
};

const WIDTH: f32 = 300.0;
const ROW: f32 = 48.0;
const HEADING: f32 = 30.0;
const ICON: f32 = 20.0;
/// Next to the icon.
const TEXT: f32 = 232.0;
/// More would be higher than a small window.
const MAX_ROWS: usize = 7;

/// Without the big player behind it.
pub(in super::super::super) fn devices_alone(devices: &Devices) -> Ui {
   boxed(panel(over_everything(), window(devices).into()))
}

pub(super) fn window(devices: &Devices) -> [Ui; 2] {
   let mut rows = Vec::new();
   match &devices.list {
      Load::Ready(list) => rows.extend(list_of(devices, list)),
      Load::Loading => rows.push(note(say("Looking for your devices"), UiColor::Muted)),
      Load::Failed(why) => rows.push(note(say(why), UiColor::Muted)),
   }
   if let Some(problem) = devices.problem {
      rows.push(note(say(problem), UiColor::Error));
   } else if devices.list.ready().is_some() {
      rows.push(note(say("Phone missing? Open Spotify there, then it shows up here"), UiColor::Muted));
   }
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      width: px(WIDTH),
      padding: edges(6.0, 6.0, 6.0, 6.0),
      corner_radii: round(radius::PANE),
      border_widths: line_around(),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   let window = Panel {
      layer: Some(Layer::Window),
      ..panel(look, rows)
   };
   at_corner(devices.corner, CLOSE_MENU, boxed(window))
}

/// The one that plays, and the ones that could.
fn list_of(devices: &Devices, list: &[Device]) -> Vec<Ui> {
   let numbered = || (0_u64..).zip(list);
   let mut rows = Vec::new();
   if let Some((index, device)) = numbered().find(|(_, device)| device.is_active) {
      rows.push(heading("Playing on"));
      rows.push(row(devices, device, index));
   }
   let others: Vec<_> = numbered().filter(|(_, device)| !device.is_active).take(MAX_ROWS).collect();
   if !others.is_empty() {
      rows.push(heading("Move the music to"));
   }
   rows.extend(others.into_iter().map(|(index, device)| row(devices, device, index)));
   rows
}

fn row(devices: &Devices, device: &Device, index: u64) -> Ui {
   let is_moving = devices.moving_to.as_ref() == Some(&device.name);
   let glyph = match device.kind {
      DeviceKind::Computer => Glyph::Computer,
      DeviceKind::Phone => Glyph::Phone,
      DeviceKind::Other => Glyph::Speaker,
   };
   let about = if is_moving {
      Some("Moving the music")
   } else if device.is_restricted {
      Some("Only works in the Spotify app")
   } else if device.is_discord() {
      Some("On this PC")
   } else {
      None
   };
   let (color, icon_color) = match (device.is_active, device.is_restricted) {
      (true, _) => (GREEN, GREEN),
      (false, true) => (UiColor::Muted, UiColor::Muted),
      (false, false) => (UiColor::Strong, UiColor::Muted),
   };
   let mut lines = vec![words(&device.name, Font::BUTTON, TEXT, color)];
   lines.extend(about.map(|about| words(say(about), Font::TINY, TEXT, UiColor::Muted)));
   let mut row = plain_row(None, vec![icon(glyph, ICON, icon_color), column(lines)]);
   row.look.height = px(ROW);
   let is_possible = !device.is_active && !device.is_restricted && devices.moving_to.is_none();
   row.press = is_possible.then(|| UiAction::new(MOVE_TO, index));
   boxed(row)
}

fn heading(text: &str) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      justify_content: Some(JustifyVal::Center),
      padding: edges(0.0, 8.0, 0.0, 8.0),
      height: px(HEADING),
      min_width: ZERO,
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![words(say(text), Font::TINY, WIDTH - 28.0, UiColor::Muted)]))
}

/// Some sentences below the devices.
fn note(text: &str, color: UiColor) -> Ui {
   let look = ElementStyle {
      padding: edges(8.0, 8.0, 8.0, 8.0),
      flex_shrink: Some(0.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![paragraph(text, Font::TINY, WIDTH - 28.0, color)]))
}

/// What the button says that opens it.
pub(in super::super) fn tooltip(is_elsewhere: bool, device: Option<&str>) -> String {
   match device.filter(|_| is_elsewhere) {
      Some(device) => say_with("Plays on {}", device),
      None => say("Play on another device").to_owned(),
   }
}
