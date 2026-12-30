//! Plays music without the Spotify app.
//!
//! Soloist is Spotify's own player without a window
//! (<https://developer.spotify.com/documentation/soloist>). It runs in the
//! background as long as Discord does and shows up in Spotify as a device, so
//! you can also pick it on your phone.
//!
//! - `install` downloads it from Spotify
//! - `process` starts it and makes sure it ends together with Discord
//! - `session` talks to it, `messages` is how that looks
//! - `clock` corrects the times it sends
//! - `keeper` is the thread that does all of that and tries again if it fails

mod clock;
mod install;
mod keeper;
mod memory;
mod messages;
mod process;
mod session;
#[cfg(test)] mod tests;

use std::{
   collections::VecDeque,
   sync::{
      Mutex,
      MutexGuard,
      PoisonError,
   },
};

pub(super) use messages::{
   Live,
   Queue,
   Queued,
};

use super::{
   language::say,
   preferences::Sound,
   state::Song,
   worker::{
      self,
      Command,
   },
};

/// What the device is called in Spotify.
pub(super) const DEVICE_NAME: &str = "Discord";

const KEY_PAGE: &str = "https://developer.spotify.com/dashboard/soloist";
const WEB_PLAYER: &str = "https://open.spotify.com";
/// Spotify's keys have 37 characters right now.
const MIN_KEY: usize = 20;
const MAX_ORDERS: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Status {
   Off,
   NoKey,
   WrongKey,
   Downloading,
   Starting,
   /// The user has to pick it in Spotify once, that's how it logs in.
   NotPaired,
   Ready,
   Failed,
}

impl Status {
   /// Shown below "Spotify" while nothing is playing.
   const fn text(self) -> &'static str {
      match self {
         Self::Off => "",
         Self::NoKey => "Add your key in the settings",
         Self::WrongKey => "The key in the settings looks wrong",
         Self::Downloading => "Getting the player from Spotify",
         Self::Starting => "Starting",
         Self::NotPaired => "Pick \"Discord\" as device in Spotify",
         Self::Ready => "Nothing is playing",
         Self::Failed => "Didn't work, see phencord.log",
      }
   }
}

/// What the player wants from Soloist.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Order {
   Command(Command),
   /// Link of a song, playlist or album.
   Play(String),
   /// Play this song after the current one.
   Queue(String),
   /// Take over from the device that plays right now.
   PlayHere,
}

struct Shared {
   /// Goes up with every change in the settings, that's how an old thread
   /// notices that it has to end.
   generation: u64,
   key:        Option<String>,
   sound:      Sound,
   /// Go on with the music as soon as it runs again.
   resume:     bool,
   status:     Status,
   live:       Live,
   orders:     VecDeque<Order>,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared {
   generation: 0,
   key:        None,
   sound:      Sound {
      loudness:     None,
      is_exclusive: false,
   },
   resume:     false,
   status:     Status::Off,
   live:       Live::NOTHING,
   orders:     VecDeque::new(),
});

fn shared() -> MutexGuard<'static, Shared> {
   SHARED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Turns it on with the key from the settings, or off with `None`. Soloist only
/// takes another `sound` when it starts, so this can restart it.
pub(super) fn configure(key: Option<&str>, sound: Sound) {
   let key = key.map(|key| key.trim().to_owned());
   let mut shared = shared();
   if shared.key == key && (shared.sound == sound || key.is_none()) {
      return;
   }
   let is_same_key = shared.key == key;
   shared.resume = is_same_key && (shared.resume || (shared.live.is_active && shared.live.is_playing()));
   shared.sound = sound;
   shared.key.clone_from(&key);
   shared.generation += 1;
   shared.live = Live::NOTHING;
   shared.orders.clear();
   shared.status = match key.as_deref() {
      None => Status::Off,
      Some("") => Status::NoKey,
      Some(key) if !is_possible(key) => Status::WrongKey,
      Some(_) => Status::Starting,
   };
   let should_run = shared.status == Status::Starting;
   let generation = shared.generation;
   drop(shared);
   if let Some(key) = key.filter(|_| should_run) {
      keeper::start(generation, key, sound, !is_same_key);
   }
}

/// Soloist refuses anything else. Much shorter ones are still being typed in.
fn is_possible(key: &str) -> bool {
   (MIN_KEY..=4_096).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_graphic())
}

fn is_current(generation: u64) -> bool {
   shared().generation == generation
}

fn set_status(generation: u64, status: Status) {
   let mut shared = shared();
   if shared.generation == generation && shared.status != status {
      shared.status = status;
      if status == Status::Ready && std::mem::take(&mut shared.resume) {
         shared.orders.push_back(Order::PlayHere);
      }
      drop(shared);
      worker::hurry();
   }
}

fn set_live(generation: u64, live: &Live) {
   let mut shared = shared();
   if shared.generation == generation && shared.live != *live {
      shared.live = live.clone();
      drop(shared);
      worker::hurry();
   }
}

fn take_orders(generation: u64) -> Vec<Order> {
   let mut shared = shared();
   if shared.generation == generation {
      shared.orders.drain(..).collect()
   } else {
      Vec::new()
   }
}

fn order(order: Order) {
   let mut shared = shared();
   if shared.status == Status::Ready && shared.orders.len() < MAX_ORDERS {
      shared.orders.push_back(order);
   }
}

pub(super) fn run(command: Command) {
   order(Order::Command(command));
}

/// Moves the music from any other device to this PC.
pub(super) fn play_here() {
   order(Order::PlayHere);
}

/// Plays a link like `spotify:album:...` from the start.
pub(super) fn play_link(uri: String) {
   order(Order::Play(uri));
}

/// Plays a link like `spotify:track:...` after the current song.
pub(super) fn queue_link(uri: String) {
   order(Order::Queue(uri));
}

pub(super) fn is_ready() -> bool {
   shared().status == Status::Ready
}

/// The song if it comes out of Discord, and not out of any other device.
pub(super) fn playing_here() -> Option<Live> {
   let shared = shared();
   let is_here = shared.live.is_active && shared.live.song.is_some();
   is_here.then(|| shared.live.clone())
}

/// Stands in for the song while nothing is playing anywhere, `None` if this is
/// turned off.
pub(super) fn idle_song() -> Option<Song> {
   let status = shared().status;
   (status != Status::Off).then(|| {
      Song {
         title: "Spotify".to_owned(),
         artist: say(status.text()).to_owned(),
         is_idle: true,
         can_control: status == Status::Ready,
         ..Song::default()
      }
   })
}

/// What a click on the cover opens, `None` for the Spotify app.
pub(super) fn page() -> Option<&'static str> {
   let shared = shared();
   match shared.status {
      Status::NoKey | Status::WrongKey => Some(KEY_PAGE),
      // Whoever plays here probably doesn't want the app to start.
      Status::Ready if shared.live.is_active => Some(WEB_PLAYER),
      _ => None,
   }
}
