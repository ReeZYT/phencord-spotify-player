//! The folder with your sounds, and the folders in it. A sound is known by its place in
//! there, like `Memes/Airhorn.mp3`.
//!
//! Phencord leaves `plugin-data` alone, everywhere else it would load its themes again for
//! every new file.

use std::{
   fs,
   io,
   path::{
      Path,
      PathBuf,
   },
};

#[cfg(not(test))] use phencord_common::PhencordPaths;

/// What `decode` understands.
pub(super) const KINDS: [&str; 7] = ["mp3", "wav", "ogg", "flac", "m4a", "mp4", "aac"];
const LONGEST_NAME: usize = 60;

/// Everything that is there, sorted by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Files {
   pub(super) folders: Vec<String>,
   pub(super) sounds:  Vec<String>,
}

#[cfg(test)]
pub(super) fn dir() -> Option<PathBuf> {
   Some(std::env::temp_dir().join(format!("phencord-soundboard-{}", std::process::id())))
}

#[cfg(not(test))]
pub(super) fn dir() -> Option<PathBuf> {
   Some(PhencordPaths::resolve().ok()?.root.join("plugin-data").join("soundboard"))
}

/// Created if it's not there yet. `folder` is one of the folders in it.
pub(super) fn sounds_dir(folder: Option<&str>) -> Option<PathBuf> {
   let mut sounds = dir()?.join("sounds");
   if let Some(folder) = folder {
      sounds.push(folder);
   }
   if let Err(e) = fs::create_dir_all(&sounds) {
      log::warn!("soundboard: could not create the folder for sounds: {e}");
      return None;
   }
   Some(sounds)
}

pub(super) fn path_of(sound: &str) -> Option<PathBuf> {
   Some(sounds_dir(None)?.join(sound))
}

/// `Memes` for `Memes/Airhorn.mp3`.
pub(super) fn folder_of(sound: &str) -> Option<&str> {
   sound.split_once('/').map(|(folder, _)| folder)
}

/// `Airhorn` for `Memes/Airhorn.mp3`.
pub(super) fn name_of(sound: &str) -> &str {
   let file = sound.rsplit('/').next().unwrap_or(sound);
   file.rsplit_once('.').map_or(file, |(name, _)| name)
}

fn in_folder(folder: Option<&str>, file: &str) -> String {
   folder.map_or_else(|| file.to_owned(), |folder| format!("{folder}/{file}"))
}

/// Folders in folders are left out.
pub(super) fn scan() -> Files {
   let mut files = Files::default();
   let Some(root) = sounds_dir(None) else {
      return files;
   };
   for path in entries(&root) {
      let Some(name) = file_name(&path) else {
         continue;
      };
      if path.is_dir() {
         let sounds = entries(&path).into_iter().filter(|path| is_sound(path));
         files.sounds.extend(sounds.filter_map(|path| Some(in_folder(Some(&name), &file_name(&path)?))));
         files.folders.push(name);
      } else if is_sound(&path) {
         files.sounds.push(name);
      }
   }
   files.folders.sort_by_cached_key(|folder| folder.to_lowercase());
   files.sounds.sort_by_cached_key(|sound| (name_of(sound).to_lowercase(), sound.clone()));
   files
}

fn entries(dir: &Path) -> Vec<PathBuf> {
   fs::read_dir(dir).into_iter().flatten().flatten().map(|entry| entry.path()).collect()
}

fn file_name(path: &Path) -> Option<String> {
   Some(path.file_name()?.to_str()?.to_owned())
}

pub(super) fn is_sound(path: &Path) -> bool {
   let kind = path.extension().map(|kind| kind.to_string_lossy().to_ascii_lowercase());
   kind.is_some_and(|kind| KINDS.contains(&kind.as_str()))
}

/// Windows doesn't allow all characters. `None` if nothing is left.
pub(super) fn clean_name(name: &str) -> Option<String> {
   let is_fine = |c: &char| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c);
   let name: String = name.chars().filter(is_fine).take(LONGEST_NAME).collect();
   let name = name.trim().trim_end_matches('.').trim_end();
   (!name.is_empty()).then(|| name.to_owned())
}

/// The same name with a number, if there is something with it already.
fn free_name(name: &str, ending: &str, is_taken: impl Fn(&str) -> bool) -> String {
   let numbered = (2..).map(|number| format!("{name} ({number}){ending}"));
   let mut names = [format!("{name}{ending}")].into_iter().chain(numbered);
   names.find(|name| !is_taken(name)).unwrap_or_default()
}

/// Returns what it's called in the end.
pub(super) fn create_folder(name: &str) -> io::Result<String> {
   let root = sounds_dir(None).ok_or(io::ErrorKind::NotFound)?;
   let name = free_name(name, "", |name| root.join(name).exists());
   fs::create_dir(root.join(&name))?;
   Ok(name)
}

/// Returns the new name.
pub(super) fn rename_folder(folder: &str, name: &str) -> io::Result<String> {
   let root = sounds_dir(None).ok_or(io::ErrorKind::NotFound)?;
   // Only other letters, like `memes` and `Memes`, are the same folder for Windows.
   let is_taken = |name: &str| name.to_lowercase() != folder.to_lowercase() && root.join(name).exists();
   let name = free_name(name, "", is_taken);
   fs::rename(root.join(folder), root.join(&name))?;
   Ok(name)
}

/// Gives a sound another folder or name, returns how it's known from now on.
pub(super) fn move_sound(sound: &str, folder: Option<&str>, name: &str) -> io::Result<String> {
   let dir = sounds_dir(folder).ok_or(io::ErrorKind::NotFound)?;
   let old = path_of(sound).ok_or(io::ErrorKind::NotFound)?;
   let ending = old.extension().map(|kind| format!(".{}", kind.to_string_lossy())).unwrap_or_default();
   let is_taken = |file: &str| in_folder(folder, file).to_lowercase() != sound.to_lowercase() && dir.join(file).exists();
   let file = free_name(name, &ending, is_taken);
   fs::rename(old, dir.join(&file))?;
   Ok(in_folder(folder, &file))
}

/// Copies sounds from somewhere else. Returns how many didn't work.
pub(super) fn add(paths: &[PathBuf], folder: Option<&str>) -> usize {
   let Some(dir) = sounds_dir(folder) else {
      return paths.len();
   };
   let copy = |path: &PathBuf| {
      let name = path.file_stem()?.to_str()?;
      let ending = format!(".{}", path.extension()?.to_str()?);
      let file = free_name(name, &ending, |file| dir.join(file).exists());
      fs::copy(path, dir.join(file)).map_err(|e| log::warn!("soundboard: could not copy a sound: {e}")).ok()
   };
   paths.iter().filter(|path| !is_sound(path) || copy(path).is_none()).count()
}
