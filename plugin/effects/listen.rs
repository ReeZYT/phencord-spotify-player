//! Hears what Spotify plays on this PC. Windows can give us the sound of a single
//! program, so games and voice chats are never part of it. Nothing is saved.

use std::{
   collections::VecDeque,
   sync::{
      Arc,
      atomic::{
         AtomicBool,
         Ordering,
      },
   },
   thread::sleep,
   time::{
      Duration,
      Instant,
   },
};

use wasapi::{
   AudioClient,
   Device,
   DeviceEnumerator,
   Direction,
   SampleType,
   SessionState,
   StreamMode,
   WasapiError,
   WaveFormat,
   initialize_mta,
};

use super::{
   hear,
   spectrum::{
      Analyzer,
      RATE,
   },
};

type Result<T> = std::result::Result<T, WasapiError>;

/// Spotify's app, and the player that runs without it.
const PROGRAMS: [&str; 2] = ["spotify.exe", "soloist.exe"];
const CHANNELS: usize = 2;
/// Of a single number, they are `f32`.
const BYTES: usize = 4;
/// Spotify isn't there yet, or it's quiet.
const TRY_AGAIN: Duration = Duration::from_secs(2);
/// Look for it again after this long without sound, maybe it was restarted.
const SILENT: Duration = Duration::from_secs(4);
const WAIT_MS: u32 = 200;

/// Stops listening when it's dropped.
pub(super) struct Listener(Arc<AtomicBool>);

impl Drop for Listener {
   fn drop(&mut self) {
      self.0.store(true, Ordering::Relaxed);
   }
}

/// `None` if there can't be another thread.
pub(super) fn start() -> Option<Listener> {
   let has_ended = Arc::new(AtomicBool::new(false));
   let listener = Listener(Arc::clone(&has_ended));
   std::thread::Builder::new()
      .name("phencord-spotify-sound".to_owned())
      .spawn(move || run(&has_ended))
      .ok()?;
   Some(listener)
}

fn run(has_ended: &AtomicBool) {
   if let Err(e) = initialize_mta().ok() {
      log::warn!("spotify player: can't listen to the music: {e}");
      return;
   }
   let mut is_logged = false;
   while !has_ended.load(Ordering::Relaxed) {
      let result = find().and_then(|process| process.map_or(Ok(()), |process| listen(process, has_ended)));
      match result {
         Err(e) if !is_logged => {
            log::info!("spotify player: can't listen to the music, the bar moves without it: {e}");
            is_logged = true;
         },
         _ => {},
      }
      let until = Instant::now() + TRY_AGAIN;
      while Instant::now() < until && !has_ended.load(Ordering::Relaxed) {
         sleep(Duration::from_millis(100));
      }
   }
}

/// The process that plays Spotify's sound right now, on any device.
fn find() -> Result<Option<u32>> {
   let devices = DeviceEnumerator::new()?.get_device_collection(Direction::Render)?;
   // A device can disappear at any time, so problems with one of them don't matter.
   Ok((&devices).into_iter().flatten().find_map(|device| find_on(&device).ok().flatten()))
}

fn find_on(device: &Device) -> Result<Option<u32>> {
   for session in &device.get_iaudiosessionmanager()?.get_audiosessionenumerator()? {
      let session = session?;
      // The path of the program is in there.
      let name = session.get_session_identifier()?.to_ascii_lowercase();
      let is_spotify = PROGRAMS.iter().any(|program| name.contains(program));
      if is_spotify && session.get_state()? == SessionState::Active {
         return session.get_process_id().map(Some);
      }
   }
   Ok(None)
}

/// Listens until nobody needs it anymore, or until it's silent for a while.
fn listen(process: u32, has_ended: &AtomicBool) -> Result<()> {
   let format = WaveFormat::new(8 * BYTES, 8 * BYTES, SampleType::Float, RATE, CHANNELS, None);
   let mut client = AudioClient::new_application_loopback_client(process, true)?;
   let mode = StreamMode::EventsShared {
      autoconvert:         true,
      buffer_duration_hns: 0,
   };
   client.initialize_client(&format, Direction::Capture, mode, None)?;
   let is_ready = client.set_get_eventhandle()?;
   let capture = client.get_audiocaptureclient()?;
   client.start_stream()?;
   let mut analyzer = Analyzer::new();
   let mut bytes = VecDeque::new();
   let mut last_sound = Instant::now();
   while !has_ended.load(Ordering::Relaxed) && last_sound.elapsed() < SILENT {
      // This is an error if nothing came, and that's fine.
      let _ = is_ready.wait_for_event(WAIT_MS);
      while capture.get_next_packet_size()?.unwrap_or(0) > 0 {
         capture.read_from_device_to_deque(&mut bytes)?;
      }
      if let Some(bands) = analyzer.add(mono(&mut bytes).into_iter()) {
         last_sound = Instant::now();
         hear(bands);
      }
   }
   client.stop_stream()
}

/// Takes all complete samples out of `bytes`, both sides mixed together.
fn mono(bytes: &mut VecDeque<u8>) -> Vec<f32> {
   const SAMPLE: usize = CHANNELS * BYTES;
   let complete = bytes.len() / SAMPLE * SAMPLE;
   let taken: Vec<u8> = bytes.drain(..complete).collect();
   let samples = taken.as_chunks::<SAMPLE>().0.iter();
   samples
      .map(|sample| {
         let sides = sample.as_chunks::<BYTES>().0.iter().map(|side| f32::from_le_bytes(*side));
         sides.sum::<f32>() / CHANNELS as f32
      })
      .collect()
}
