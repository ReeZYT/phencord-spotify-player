//! The window of Windows that asks for a file. `hook.sh` adds this next to the plugins,
//! because `unsafe` is forbidden in the player itself.

use std::{
   ffi::{
      OsString,
      c_void,
   },
   os::windows::ffi::OsStringExt as _,
   path::PathBuf,
};

/// Windows' `OPENFILENAMEW`.
#[repr(C)]
struct OpenFileName {
   size:             u32,
   owner:            *mut c_void,
   instance:         *mut c_void,
   filter:           *const u16,
   custom_filter:    *mut u16,
   max_custom:       u32,
   filter_index:     u32,
   file:             *mut u16,
   max_file:         u32,
   file_title:       *mut u16,
   max_title:        u32,
   initial_dir:      *const u16,
   title:            *const u16,
   flags:            u32,
   file_offset:      u16,
   extension_offset: u16,
   extension:        *const u16,
   custom_data:      isize,
   hook:             *const c_void,
   template:         *const u16,
   reserved:         *mut c_void,
   reserved_too:     u32,
   more_flags:       u32,
}

#[link(name = "comdlg32")]
unsafe extern "system" {
   fn GetOpenFileNameW(dialog: *mut OpenFileName) -> i32;
}

const NO_CHANGE_DIR: u32 = 0x0000_0008;
const MUST_EXIST: u32 = 0x0000_1800;
const EXPLORER: u32 = 0x0008_0000;
const MAX_LENGTH: usize = 4096;

fn wide(text: &str) -> Vec<u16> {
   text.encode_utf16().chain([0]).collect()
}

/// Waits until somebody has chosen a file, `None` if it was closed. `kinds` is like
/// `*.png;*.jpg`.
pub(crate) fn choose(title: &str, kinds: &str) -> Option<PathBuf> {
   let title = wide(title);
   let filter = wide(&format!("{kinds}\0{kinds}\0"));
   let mut name = vec![0_u16; MAX_LENGTH];
   // SAFETY: all fields are numbers or pointers, zeros mean that they aren't used.
   let mut dialog = unsafe { std::mem::zeroed::<OpenFileName>() };
   dialog.size = size_of::<OpenFileName>() as u32;
   dialog.owner = crate::native_input::attached_hwnd();
   dialog.filter = filter.as_ptr();
   dialog.file = name.as_mut_ptr();
   dialog.max_file = MAX_LENGTH as u32;
   dialog.title = title.as_ptr();
   dialog.flags = NO_CHANGE_DIR | MUST_EXIST | EXPLORER;
   // SAFETY: all texts live longer than the call, and `max_file` is the length of `name`.
   if unsafe { GetOpenFileNameW(&raw mut dialog) } == 0 {
      return None;
   }
   let end = name.iter().position(|c| *c == 0)?;
   Some(PathBuf::from(OsString::from_wide(&name[..end]))).filter(|path| path.is_file())
}
