//! Reads a sound file, the way Discord's microphone needs it.

use std::{
   f64::consts::PI,
   fs::File,
   path::Path,
};

use symphonia::core::{
   audio::SampleBuffer,
   codecs::{
      CODEC_TYPE_NULL,
      DecoderOptions,
   },
   errors::Error,
   formats::{
      FormatOptions,
      FormatReader,
      Track,
   },
   io::MediaSourceStream,
   meta::MetadataOptions,
   probe::Hint,
};

use super::shared::RATE;

/// A whole film would need too much memory.
const MAX_SECONDS: usize = 10 * 60;
/// About as loud as somebody who speaks.
const LEVEL: f32 = 0.12;
/// Noise would become louder than the sound otherwise.
const MAX_GAIN: f32 = 8.0;
/// How many samples on each side count for a new one.
const REACH: f64 = 16.0;

fn open(path: &Path) -> Result<Box<dyn FormatReader>, Error> {
   let stream = MediaSourceStream::new(Box::new(File::open(path)?), Default::default());
   let mut hint = Hint::new();
   if let Some(kind) = path.extension().and_then(|kind| kind.to_str()) {
      hint.with_extension(kind);
   }
   let options = FormatOptions {
      enable_gapless: true,
      ..FormatOptions::default()
   };
   Ok(symphonia::default::get_probe().format(&hint, stream, &options, &MetadataOptions::default())?.format)
}

fn track_of(format: &dyn FormatReader) -> Result<&Track, Error> {
   let track = format.tracks().iter().find(|track| track.codec_params.codec != CODEC_TYPE_NULL);
   track.ok_or(Error::Unsupported("there is no sound in it"))
}

/// How long it is, `None` if it can't be read. Most files say it, so this is fast.
pub(super) fn seconds(path: &Path) -> Option<u32> {
   let format = open(path).ok()?;
   let codec = &track_of(&*format).ok()?.codec_params;
   let seconds = match (codec.n_frames, codec.sample_rate) {
      (Some(frames), Some(rate)) if rate > 0 => frames as f64 / f64::from(rate),
      _ => decode(path).ok()?.len() as f64 / RATE as f64,
   };
   Some((seconds.round() as u32).max(1))
}

/// Makes quiet and loud sounds about equally loud. Silence in between doesn't count.
pub(super) fn level(samples: &mut [f32]) {
   let power = |part: &[f32]| part.iter().map(|sample| sample * sample).sum::<f32>() / part.len() as f32;
   let parts: Vec<_> = samples.chunks(RATE / 20).map(power).collect();
   let loudest = parts.iter().copied().fold(0.0, f32::max);
   let heard: Vec<_> = parts.into_iter().filter(|part| *part > loudest / 100.0).collect();
   if heard.is_empty() {
      return;
   }
   let loudness = (heard.iter().sum::<f32>() / heard.len() as f32).sqrt();
   let gain = (LEVEL / loudness).min(MAX_GAIN);
   samples.iter_mut().for_each(|sample| *sample *= gain);
}

/// One channel with [`RATE`].
pub(super) fn decode(path: &Path) -> Result<Vec<f32>, Error> {
   let mut format = open(path)?;
   let track = track_of(&*format)?;
   let id = track.id;
   let mut decoder = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;
   let mut samples = Vec::new();
   let mut rate = RATE;
   // It ends with an error, there is no other sign for it.
   while let Ok(packet) = format.next_packet() {
      if packet.track_id() != id {
         continue;
      }
      let decoded = match decoder.decode(&packet) {
         Ok(decoded) => decoded,
         // Only this part of the file is broken.
         Err(Error::DecodeError(_)) => continue,
         Err(e) => return Err(e),
      };
      let spec = *decoded.spec();
      let mut buffer = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
      buffer.copy_interleaved_ref(decoded);
      let channels = spec.channels.count().max(1);
      rate = spec.rate.max(1) as usize;
      samples.extend(buffer.samples().chunks_exact(channels).map(|frame| frame.iter().sum::<f32>() / channels as f32));
      if samples.len() > rate * MAX_SECONDS {
         break;
      }
   }
   if samples.is_empty() {
      return Err(Error::DecodeError("it's empty"));
   }
   Ok(resample(samples, rate))
}

/// Calculates what is between the samples, with the usual sinc curve.
pub(super) fn resample(samples: Vec<f32>, rate: usize) -> Vec<f32> {
   if rate == RATE {
      return samples;
   }
   let step = rate as f64 / RATE as f64;
   // Tones that the new rate can't have would turn into noise.
   let cutoff = (1.0 / step).min(1.0);
   let reach = REACH / cutoff;
   let count = (samples.len() as f64 / step) as usize;
   (0..count)
      .map(|index| {
         let middle = index as f64 * step;
         let first = (middle - reach).ceil().max(0.0) as usize;
         let last = ((middle + reach) as usize).min(samples.len() - 1);
         let sum: f64 = (first..=last)
            .map(|at| {
               let distance = at as f64 - middle;
               let window = 0.5 + 0.5 * (PI * distance / reach).cos();
               f64::from(samples[at]) * sinc(distance * cutoff) * window * cutoff
            })
            .sum();
         sum as f32
      })
      .collect()
}

fn sinc(x: f64) -> f64 {
   if x.abs() < 1e-9 { 1.0 } else { (PI * x).sin() / (PI * x) }
}
