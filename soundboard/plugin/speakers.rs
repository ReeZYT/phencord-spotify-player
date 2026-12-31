//! Lets you hear the sounds as well, on the speakers that Windows uses.

use std::{
   collections::VecDeque,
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

use wasapi::{
   DeviceEnumerator,
   Direction,
   SampleType,
   StreamMode,
   WasapiError,
   WaveFormat,
   initialize_mta,
};

use super::shared::RATE;

const CHANNELS: usize = 2;
/// Of a single number, they are `f32`.
const BYTES: usize = 4;
const WAIT_MS: u32 = 200;
/// Lets go of the speakers after this long without a sound.
const SILENT: Duration = Duration::from_secs(2);
/// More than this only waits if the speakers hang.
const MAX_WAITING: usize = RATE / 2;

struct Queue {
   samples:    VecDeque<f32>,
   has_thread: bool,
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue {
   samples:    VecDeque::new(),
   has_thread: false,
});

fn queue() -> MutexGuard<'static, Queue> {
   QUEUE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn send(samples: &[f32]) {
   let mut queue = queue();
   if queue.samples.len() < MAX_WAITING {
      queue.samples.extend(samples);
   }
   if !queue.has_thread {
      let thread = std::thread::Builder::new().name("phencord-soundboard-speakers".to_owned());
      queue.has_thread = thread.spawn(run).is_ok();
   }
}

fn run() {
   if let Err(e) = initialize_mta().ok().map_err(WasapiError::from).and_then(|()| play()) {
      log::warn!("soundboard: you can't hear the sounds yourself: {e}");
      // Don't try again for every bit of the sound.
      std::thread::sleep(SILENT);
   }
   let mut queue = queue();
   queue.samples.clear();
   queue.has_thread = false;
}

fn play() -> Result<(), WasapiError> {
   let device = DeviceEnumerator::new()?.get_default_device(Direction::Render)?;
   let mut client = device.get_iaudioclient()?;
   let format = WaveFormat::new(8 * BYTES, 8 * BYTES, SampleType::Float, RATE, CHANNELS, None);
   let mode = StreamMode::EventsShared {
      autoconvert:         true,
      buffer_duration_hns: 0,
   };
   client.initialize_client(&format, Direction::Render, mode, None)?;
   let is_ready = client.set_get_eventhandle()?;
   let render = client.get_audiorenderclient()?;
   client.start_stream()?;
   let mut last_sound = Instant::now();
   while last_sound.elapsed() < SILENT {
      let count = client.get_available_space_in_frames()? as usize;
      let mut queue = queue();
      if !queue.samples.is_empty() {
         last_sound = Instant::now();
      }
      let ready = queue.samples.len().min(count);
      let samples: Vec<_> = queue.samples.drain(..ready).collect();
      drop(queue);
      let samples = samples.into_iter().chain(std::iter::repeat(0.0)).take(count);
      let bytes: Vec<u8> = samples.flat_map(|sample| [sample.clamp(-1.0, 1.0).to_le_bytes(); CHANNELS]).flatten().collect();
      if count > 0 {
         render.write_to_device(&bytes, None)?;
      }
      is_ready.wait_for_event(WAIT_MS)?;
   }
   client.stop_stream()
}
