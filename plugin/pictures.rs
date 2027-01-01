//! Asks for a picture on this PC, `host/open_file` shows the window for that.

use std::path::PathBuf;

/// Waits until somebody has chosen one, `None` if it was closed.
#[cfg(all(target_os = "windows", not(test)))]
pub(super) fn choose(title: &str) -> Option<PathBuf> {
   crate::plugins::spotify_open_file::choose(title, "*.png;*.jpg;*.jpeg;*.webp")
}

#[cfg(not(all(target_os = "windows", not(test))))]
pub(super) const fn choose(_title: &str) -> Option<PathBuf> {
   None
}
