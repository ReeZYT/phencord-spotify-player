//! The connection to a running Soloist.

use std::{
   io::{
      ErrorKind,
      Read,
      Write,
   },
   net::{
      Ipv4Addr,
      SocketAddr,
      TcpStream,
   },
   time::Duration,
};

use anyhow::{
   Context as _,
   Result,
   bail,
};
use serde_json::Value;
use tungstenite::{
   Error,
   Message,
   WebSocket,
};

use super::{
   Order,
   Status,
   super::worker::Command,
   clock::ServerClock,
   memory::Memory,
   messages::{
      Live,
      Queue,
      add_to_queue,
      messages_for,
      play_uri,
      position,
      simple,
      speed,
   },
};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// A click waits this long at most.
const READ_TIMEOUT: Duration = Duration::from_millis(100);
/// How long each step of [`Begin`] may take.
const STEP_MS: u64 = 3_000;

/// Starting the music while Soloist isn't the active device takes a few steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Begin {
   No,
   /// Asked Spotify to switch to this device.
   Switching { since: u64 },
   /// Asked it to go on with what played last.
   Playing { since: u64 },
}

pub(super) struct Session<S> {
   socket:              WebSocket<S>,
   pub(super) live:     Live,
   pub(super) is_login: bool,
   begin:               Begin,
   clock:               ServerClock,
}

pub(super) fn connect(port: u16) -> Result<Session<TcpStream>> {
   let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
   let stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT)?;
   stream.set_nodelay(true)?;
   stream.set_read_timeout(Some(CONNECT_TIMEOUT))?;
   stream.set_write_timeout(Some(CONNECT_TIMEOUT))?;
   let (socket, _) = tungstenite::client(format!("ws://{address}/"), stream)
      .ok()
      .context("Soloist didn't answer")?;
   socket.get_ref().set_read_timeout(Some(READ_TIMEOUT))?;
   Ok(Session {
      socket,
      live: Live::NOTHING,
      is_login: false,
      begin: Begin::No,
      clock: ServerClock::default(),
   })
}

impl<S: Read + Write> Session<S> {
   pub(super) const fn status(&self) -> Status {
      if self.is_login { Status::Ready } else { Status::NotPaired }
   }

   fn send(&mut self, message: &Value) -> Result<()> {
      self.socket.send(Message::text(message.to_string()))?;
      Ok(())
   }

   /// Waits a moment for news from Soloist. `now` says how late it is in ms since
   /// 1970.
   pub(super) fn read(&mut self, now: impl FnOnce() -> u64) -> Result<()> {
      match self.socket.read() {
         Ok(Message::Text(text)) => {
            match serde_json::from_str(&text) {
               Ok(mut event) => {
                  let time = now();
                  self.clock.translate(&mut event, time);
                  self.on_event(&event, time)
               },
               Err(e) => bail!("got something that isn't JSON: {e}"),
            }
         },
         Ok(Message::Close(_)) => bail!("Soloist closed the connection"),
         Ok(_) => Ok(()),
         Err(Error::Io(e)) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            Ok(())
         },
         Err(e) => Err(e.into()),
      }
   }

   fn on_event(&mut self, event: &Value, time: u64) -> Result<()> {
      match event["type"].as_str().unwrap_or_default() {
         "auth_state" => {
            self.is_login = event["logged_in"] == true;
            if !self.is_login {
               self.live = Live::NOTHING;
               return Ok(());
            }
            self.live.is_active = event["is_active"] == true;
            self.send(&simple("get_state"))?;
            // After this it tells us about every change.
            self.send(&simple("get_queue"))
         },
         "playback_state" => {
            self.is_login = true;
            self.live = Live {
               queue: std::mem::take(&mut self.live.queue),
               ..Live::parse(event, time)
            };
            Ok(())
         },
         "queue_changed" => {
            self.live.queue = Queue::parse(event);
            Ok(())
         },
         "position_sync" => {
            if let Some(song) = &mut self.live.song {
               song.position = position(&event["position"], time).or(song.position);
               song.speed = speed(&event["position"]);
            }
            Ok(())
         },
         "error" => {
            log::info!("spotify player: Soloist refused something: {}", event["message"]);
            Ok(())
         },
         "command_result" => Ok(()),
         // Every other event only tells a part of it, so ask for everything.
         _ if self.is_login => self.send(&simple("get_state")),
         _ => Ok(()),
      }
   }

   pub(super) fn run(&mut self, order: Order, time: u64) -> Result<()> {
      let has_song = self.live.is_active && self.live.song.is_some();
      match order {
         Order::PlayHere => self.begin(time),
         Order::Play(uri) => self.send(&play_uri(&uri)),
         Order::Queue(uri) => self.send(&add_to_queue(&uri)),
         Order::Command(Command::Toggle) if !has_song => self.begin(time),
         Order::Command(command) => {
            for message in messages_for(command, self.live.is_playing()) {
               self.send(&message)?;
            }
            if let (Command::Toggle, Some(song)) = (command, &mut self.live.song) {
               // A second click can come before the answer.
               song.is_playing = !song.is_playing;
            }
            Ok(())
         },
      }
   }

   fn begin(&mut self, time: u64) -> Result<()> {
      self.begin = Begin::Switching { since: time };
      self.send(&simple("activate"))
   }

   /// Does the next step if the music is supposed to start.
   pub(super) fn go_on(&mut self, memory: &Memory, time: u64) -> Result<()> {
      match self.begin {
         Begin::No => {},
         Begin::Switching { since } => {
            if self.live.is_active || time >= since + STEP_MS {
               self.begin = Begin::Playing { since: time };
               self.send(&simple("play"))?;
            }
         },
         Begin::Playing { .. } if self.live.is_playing() => self.begin = Begin::No,
         Begin::Playing { since } => {
            if time >= since + STEP_MS {
               self.begin = Begin::No;
               // Spotify doesn't always know anymore what played last.
               if let (None, Some(uri)) = (&self.live.song, &memory.context) {
                  self.send(&play_uri(uri))?;
               }
            }
         },
      }
      Ok(())
   }
}
