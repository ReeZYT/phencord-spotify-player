//! Reading files.

use std::fs;

use super::super::{
   decode::{
      decode,
      resample,
      seconds,
   },
   shared::RATE,
};

fn tone(rate: usize, frequency: f32, seconds: f32) -> Vec<f32> {
   let step = std::f32::consts::TAU * frequency / rate as f32;
   (0..(rate as f32 * seconds) as usize).map(|index| (index as f32 * step).sin() * 0.5).collect()
}

/// How often it goes up through zero.
fn waves(samples: &[f32]) -> usize {
   samples.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
}

/// A WAV file with two equal channels.
fn wav(rate: u32, samples: &[f32]) -> Vec<u8> {
   let data: Vec<u8> = samples.iter().flat_map(|sample| [((sample * 32767.0) as i16).to_le_bytes(); 2]).flatten().collect();
   let mut file = b"RIFF".to_vec();
   file.extend((36 + data.len() as u32).to_le_bytes());
   file.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
   file.extend(rate.to_le_bytes());
   file.extend((rate * 4).to_le_bytes());
   file.extend(b"\x04\0\x10\0data");
   file.extend((data.len() as u32).to_le_bytes());
   file.extend(data);
   file
}

#[test]
fn reads_a_file_at_the_right_speed() {
   let path = std::env::temp_dir().join(format!("phencord-soundboard-speed-{}.wav", std::process::id()));
   fs::write(&path, wav(44_100, &tone(44_100, 440.0, 1.0))).unwrap();
   let (samples, length) = (decode(&path).unwrap(), seconds(&path));
   fs::write(&path, "not a sound").unwrap();
   let broken = decode(&path);
   fs::remove_file(&path).unwrap();
   assert!(samples.len().abs_diff(RATE) < 10, "{}", samples.len());
   assert_eq!(length, Some(1));
   assert!(waves(&samples).abs_diff(440) <= 1);
   let loudest = samples.iter().fold(0.0_f32, |loudest, sample| loudest.max(sample.abs()));
   assert!((loudest - 0.5).abs() < 0.02, "{loudest}");
   assert!(broken.is_err());
}

#[test]
fn removes_tones_that_do_not_fit() {
   let samples = resample(tone(96_000, 40_000.0, 0.2), 96_000);
   let middle = &samples[1000..samples.len() - 1000];
   assert!(middle.iter().all(|sample| sample.abs() < 0.02));
}
