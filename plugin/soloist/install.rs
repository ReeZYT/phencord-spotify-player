//! Gets Soloist from Spotify. Nobody else is allowed to hand it out, so it can't
//! come with the plugin.

use std::{
   fs::{
      self,
      File,
   },
   io::{
      self,
      Read as _,
   },
   path::{
      Path,
      PathBuf,
   },
   process::{
      Command,
      Stdio,
   },
   time::Duration,
};

use anyhow::{
   Context as _,
   Result,
   ensure,
};

use super::process::hidden;

const URL: &str = "https://soloist-builds.spotifycdn.com/soloist_release_windows_x86_64.zip";
const EXE: &str = "soloist.exe";
/// Exists since the download was complete.
const DONE: &str = "downloaded";
/// Every build stops working after 90 days, so get a new one long before that.
const MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const TIMEOUT: Duration = Duration::from_secs(10 * 60);
const MAX_BYTES: u64 = 500 * 1024 * 1024;

/// Where it is, if it was downloaded before.
pub(super) fn find(dir: &Path) -> Option<PathBuf> {
   let folder = dir.join("soloist");
   folder.join(DONE).is_file().then(|| exe_in(&folder))?
}

pub(super) fn is_old(dir: &Path) -> bool {
   fs::metadata(dir.join("soloist").join(DONE))
      .and_then(|file| file.modified())
      .is_ok_and(|time| time.elapsed().is_ok_and(|age| age > MAX_AGE))
}

/// Makes sure that the next start downloads it again.
pub(super) fn forget(dir: &Path) {
   let _ = fs::remove_file(dir.join("soloist").join(DONE));
}

/// Downloads the newest build. The old one stays if that fails.
pub(super) fn download(dir: &Path) -> Result<PathBuf> {
   let new = dir.join("soloist.new");
   let zip = dir.join("soloist.zip");
   let _ = fs::remove_dir_all(&new);
   fs::create_dir_all(&new)?;
   let answer = ureq::AgentBuilder::new()
      .timeout(TIMEOUT)
      .https_only(true)
      .build()
      .get(URL)
      .call()?;
   let mut file = File::create(&zip)?;
   io::copy(&mut answer.into_reader().take(MAX_BYTES), &mut file)?;
   drop(file);
   let unpacked = unpack(&zip, &new);
   let _ = fs::remove_file(&zip);
   unpacked?;
   exe_in(&new).context("there is no soloist.exe in the download")?;
   fs::write(new.join(DONE), "")?;

   let folder = dir.join("soloist");
   if folder.exists() {
      fs::remove_dir_all(&folder).context("could not remove the old one")?;
   }
   fs::rename(&new, &folder)?;
   exe_in(&folder).context("soloist.exe is gone")
}

/// Windows has its own `tar` that can also read zips.
fn unpack(zip: &Path, folder: &Path) -> Result<()> {
   let windows = std::env::var_os("SystemRoot").context("SystemRoot is not set")?;
   let mut tar = Command::new(Path::new(&windows).join("System32").join("tar.exe"));
   tar.arg("-xf").arg(zip).arg("-C").arg(folder).stdin(Stdio::null());
   let status = hidden(&mut tar).status().context("could not start tar")?;
   ensure!(status.success(), "could not unzip it: {status}");
   Ok(())
}

/// It's either right in the folder or in a single one inside of it.
fn exe_in(folder: &Path) -> Option<PathBuf> {
   let direct = folder.join(EXE);
   if direct.is_file() {
      return Some(direct);
   }
   fs::read_dir(folder)
      .ok()?
      .flatten()
      .map(|entry| entry.path().join(EXE))
      .find(|exe| exe.is_file())
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn only_finds_complete_downloads() {
      let dir = std::env::temp_dir().join(format!("phencord-soloist-{}", std::process::id()));
      let _ = fs::remove_dir_all(&dir);
      let folder = dir.join("soloist").join("soloist-2.1.0");
      fs::create_dir_all(&folder).unwrap();
      fs::write(folder.join(EXE), "").unwrap();
      assert_eq!(find(&dir), None);
      fs::write(dir.join("soloist").join(DONE), "").unwrap();
      assert_eq!(find(&dir), Some(folder.join(EXE)));
      assert!(!is_old(&dir));
      let _ = fs::remove_dir_all(&dir);
   }
}
