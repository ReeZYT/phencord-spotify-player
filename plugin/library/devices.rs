//! Where the music comes out: the window with all of your devices, and moving the
//! music to one of them. Spotify only knows a phone while its app is open there.

use std::time::{
   Duration,
   Instant,
};

use serde_json::json;

use super::{
   super::{
      soloist::{
         self,
         DEVICE_NAME,
      },
      source::music_moves,
      worker as player,
   },
   Job,
   Load,
   answers,
   shared,
   shelf::Corner,
   web::{
      Problem,
      Web,
   },
   worker::{
      change,
      either,
   },
};

/// While the window is open, so that a phone shows up soon after Spotify was opened
/// there.
const BETWEEN: Duration = Duration::from_secs(4);
const AFTER_PROBLEM: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum DeviceKind {
   Computer,
   Phone,
   /// Speakers, TVs, consoles and so on.
   Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) struct Device {
   /// Spotify doesn't always tell it.
   pub(in super::super) id:            Option<String>,
   pub(in super::super) name:          String,
   pub(in super::super) kind:          DeviceKind,
   pub(in super::super) is_active:     bool,
   /// Only Spotify's own apps can control it.
   pub(in super::super) is_restricted: bool,
}

impl Device {
   /// Whether it's our own player, see `soloist`.
   pub(in super::super) fn is_discord(&self) -> bool {
      self.name == DEVICE_NAME
   }
}

/// The window that asks where the music should come out.
#[derive(Clone, Debug)]
pub(in super::super) struct Devices {
   pub(in super::super) corner:    Option<Corner>,
   pub(in super::super) list:      Load<Vec<Device>>,
   /// Name of the one that was clicked, until the music is there.
   pub(in super::super) moving_to: Option<String>,
   /// Why the last click didn't work.
   pub(in super::super) problem:   Option<&'static str>,
   ask_at:                         Instant,
}

impl Devices {
   pub(in super::super) fn new(corner: Option<Corner>, list: Load<Vec<Device>>) -> Self {
      Self {
         corner,
         list,
         moving_to: None,
         problem: None,
         ask_at: Instant::now(),
      }
   }

   /// How long until the list has to be loaded again.
   pub(super) fn time_left(&self) -> Duration {
      self.ask_at.saturating_duration_since(Instant::now())
   }
}

pub(in super::super) fn open_devices(corner: Option<Corner>) {
   let mut shared = shared();
   shared.shelf_or_new().devices = Some(Devices::new(corner, Load::Loading));
   shared.start_thread();
}

pub(in super::super) fn close_devices() {
   if let Some(shelf) = &mut shared().shelf {
      shelf.devices = None;
   }
}

/// This window can also be open without the big player.
pub(in super::super) fn is_choosing_device() -> bool {
   shared().shelf.as_ref().is_some_and(|shelf| shelf.devices.is_some())
}

/// Moves the music to the device at this position.
pub(in super::super) fn choose_device(index: u64) {
   let mut shared = shared();
   let Some(devices) = shared.shelf.as_mut().and_then(|shelf| shelf.devices.as_mut()) else {
      return;
   };
   let device = devices.list.ready().and_then(|list| list.get(index as usize)).cloned();
   let is_possible = |device: &Device| !device.is_active && !device.is_restricted;
   let Some(device) = device.filter(is_possible).filter(|_| devices.moving_to.is_none()) else {
      return;
   };
   devices.moving_to = Some(device.name.clone());
   devices.problem = None;
   shared.add(Job::MoveTo(device));
}

impl Web {
   pub(super) fn devices(&mut self) -> Result<Vec<Device>, Problem> {
      Ok(answers::devices(&self.get("/me/player/devices", &[])?))
   }

   /// With `is_playing` it also starts there, otherwise it stays paused.
   fn move_to(&mut self, id: &str, is_playing: bool) -> Result<(), Problem> {
      let body = json!({ "device_ids": [id], "play": is_playing });
      self.request("PUT", "/me/player", &[], Some(&body)).map(|_| ())
   }
}

pub(super) fn load(generation: u64, web: &mut Web, own: &mut Web) {
   let answer = either(web, own, Web::devices).map(|list| {
      let is_playing_here = soloist::playing_here().is_some();
      sorted(list, soloist::is_ready().then_some(is_playing_here))
   });
   if let Err(problem) = &answer {
      log::info!("spotify player: could not load the devices: {problem:?}");
   }
   change(generation, |shelf| {
      let Some(devices) = &mut shelf.devices else {
         return;
      };
      devices.ask_at = Instant::now() + if answer.is_ok() { BETWEEN } else { AFTER_PROBLEM };
      match answer {
         Ok(list) => devices.list = Load::Ready(list),
         // Old ones are still better than none.
         Err(problem) if devices.list.ready().is_none() => {
            devices.list = Load::Failed(problem.text().to_owned());
         },
         Err(_) => {},
      }
   });
}

/// Discord first, and the others by name so that they don't jump around. Spotify can
/// be late, so `plays_here` says what our own player knows, `None` if it's off.
fn sorted(mut list: Vec<Device>, plays_here: Option<bool>) -> Vec<Device> {
   if let Some(plays_here) = plays_here {
      if !list.iter().any(Device::is_discord) {
         list.push(Device {
            id:            None,
            name:          DEVICE_NAME.to_owned(),
            kind:          DeviceKind::Computer,
            is_active:     false,
            is_restricted: false,
         });
      }
      for device in &mut list {
         device.is_active = if device.is_discord() { plays_here } else { device.is_active && !plays_here };
      }
   }
   list.sort_by_key(|device| (!device.is_discord(), device.name.to_lowercase()));
   list
}

pub(super) fn move_music(generation: u64, web: &mut Web, own: &mut Web, device: &Device) {
   let is_to_discord = device.is_discord() && soloist::is_ready();
   let is_playing = player::current().is_some_and(|now| now.song().is_playing);
   let result = match &device.id {
      _ if is_to_discord => {
         soloist::play_here();
         Ok(())
      },
      Some(id) => either(web, own, |web| web.move_to(id, is_playing)),
      None => Err(Problem::NotFound),
   };
   match &result {
      Ok(()) => music_moves(),
      Err(problem) => log::info!("spotify player: could not move the music: {problem:?}"),
   }
   change(generation, |shelf| {
      match result {
         Ok(()) => {
            shelf.devices = None;
            shelf.is_moved = !is_to_discord;
         },
         Err(problem) => {
            if let Some(devices) = &mut shelf.devices {
               devices.moving_to = None;
               devices.problem = Some(match problem {
                  Problem::NotFound => "It can't be reached. Open Spotify there and try again",
                  _ => problem.text(),
               });
            }
         },
      }
   });
   player::hurry();
}

/// Whether somebody has moved the music away from Discord, then new songs are played
/// there too.
pub(super) fn is_moved() -> bool {
   let is_back = soloist::playing_here().is_some();
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return false;
   };
   shelf.is_moved &= !is_back;
   shelf.is_moved
}

#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;
