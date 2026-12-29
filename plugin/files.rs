//! Where Soloist and the logins are saved. `uninstall.cmd` removes it.
//!
//! Phencord loads its themes again whenever something changes in its folder, and
//! Soloist writes files every few seconds. Only `plugin-data` is left out of that.

use std::{
   fs,
   path::{
      Path,
      PathBuf,
   },
   sync::LazyLock,
};

use phencord_common::PhencordPaths;

const NAME: &str = "spotify-player";

pub(super) fn dir() -> Option<PathBuf> {
   static DIR: LazyLock<Option<PathBuf>> =
      LazyLock::new(|| Some(moved(&PhencordPaths::resolve().ok()?.root)));
   DIR.clone()
}

/// Older versions had it next to `plugin-data`.
fn moved(root: &Path) -> PathBuf {
   let (old, new) = (root.join(NAME), root.join("plugin-data").join(NAME));
   if new.exists() || !old.exists() {
      return new;
   }
   let result = fs::create_dir_all(root.join("plugin-data")).and_then(|()| fs::rename(&old, &new));
   match result {
      Ok(()) => new,
      Err(e) => {
         // Something still uses it, so try again next time.
         log::warn!("spotify player: could not move its folder: {e}");
         old
      },
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn keeps_the_login_of_older_versions() {
      let root = std::env::temp_dir().join(format!("phencord-player-files-{}", std::process::id()));
      let _ = fs::remove_dir_all(&root);
      let new = root.join("plugin-data").join(NAME);
      assert_eq!(moved(&root), new);

      fs::create_dir_all(root.join(NAME)).unwrap();
      fs::write(root.join(NAME).join("login.json"), "{}").unwrap();
      assert_eq!(moved(&root), new);
      assert!(new.join("login.json").exists() && !root.join(NAME).exists());
      assert_eq!(moved(&root), new);
      fs::remove_dir_all(&root).unwrap();
   }
}
