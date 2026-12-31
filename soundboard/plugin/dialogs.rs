//! Windows of Windows itself: the one that asks for files, and the recycle bin.

use std::{
   ffi::{
      OsString,
      c_void,
   },
   os::windows::ffi::{
      OsStrExt,
      OsStringExt,
   },
   path::{
      Path,
      PathBuf,
   },
   ptr,
};

use super::{
   files::KINDS,
   windows::wide,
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

/// Windows' `SHFILEOPSTRUCTW`.
#[repr(C)]
struct FileOperation {
   window:     *mut c_void,
   what:       u32,
   from:       *const u16,
   to:         *const u16,
   flags:      u16,
   is_aborted: i32,
   names:      *mut c_void,
   title:      *const u16,
}

#[link(name = "comdlg32")]
unsafe extern "system" {
   fn GetOpenFileNameW(dialog: *mut OpenFileName) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
   fn SHFileOperationW(operation: *mut FileOperation) -> i32;
}

const NO_CHANGE_DIR: u32 = 0x0000_0008;
const ALLOW_MULTISELECT: u32 = 0x0000_0200;
const MUST_EXIST: u32 = 0x0000_1800;
const EXPLORER: u32 = 0x0008_0000;
/// Enough for a few hundred names.
const MAX_LENGTH: usize = 64 * 1024;

const DELETE: u32 = 3;
/// Into the recycle bin, and without any windows.
const QUIETLY: u16 = 0x0040 | 0x0010 | 0x0004 | 0x0400;

/// Waits until somebody has chosen files, empty if it was closed.
pub(super) fn choose_sounds(title: &str) -> Vec<PathBuf> {
   let title = wide(title);
   let kinds = KINDS.map(|kind| format!("*.{kind}")).join(";");
   let filter = wide(&format!("{kinds}\0{kinds}\0"));
   let mut names = vec![0_u16; MAX_LENGTH];
   // SAFETY: all fields are numbers or pointers, zeros mean that they aren't used.
   let mut dialog = unsafe { std::mem::zeroed::<OpenFileName>() };
   dialog.size = size_of::<OpenFileName>() as u32;
   dialog.owner = crate::native_input::attached_hwnd();
   dialog.filter = filter.as_ptr();
   dialog.file = names.as_mut_ptr();
   dialog.max_file = MAX_LENGTH as u32;
   dialog.title = title.as_ptr();
   dialog.flags = NO_CHANGE_DIR | ALLOW_MULTISELECT | MUST_EXIST | EXPLORER;
   // SAFETY: all texts live longer than the call, and `max_file` is the length of `names`.
   if unsafe { GetOpenFileNameW(&raw mut dialog) } == 0 {
      return Vec::new();
   }
   paths_in(&names)
}

/// One file is the whole path. For several it's the folder first, and then the names.
fn paths_in(names: &[u16]) -> Vec<PathBuf> {
   let mut parts = names.split(|c| *c == 0).take_while(|part| !part.is_empty()).map(OsString::from_wide);
   let Some(first) = parts.next().map(PathBuf::from) else {
      return Vec::new();
   };
   let several: Vec<_> = parts.map(|name| first.join(name)).collect();
   if several.is_empty() { vec![first] } else { several }
}

/// Returns whether it's in the recycle bin now.
pub(super) fn recycle(path: &Path) -> bool {
   // It's a list that ends with an empty text. Windows only knows its own slashes here.
   let slash = |c: u16| if c == u16::from(b'/') { u16::from(b'\\') } else { c };
   let from: Vec<u16> = path.as_os_str().encode_wide().map(slash).chain([0, 0]).collect();
   let mut operation = FileOperation {
      window:     ptr::null_mut(),
      what:       DELETE,
      from:       from.as_ptr(),
      to:         ptr::null(),
      flags:      QUIETLY,
      is_aborted: 0,
      names:      ptr::null_mut(),
      title:      ptr::null(),
   };
   // SAFETY: `from` lives longer than the call.
   let result = unsafe { SHFileOperationW(&raw mut operation) };
   result == 0 && operation.is_aborted == 0
}
