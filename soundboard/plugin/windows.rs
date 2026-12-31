//! What we need from Windows.

// Phencord has its own types for some of these.
#![allow(clashing_extern_declarations)]

use std::ffi::c_void;

pub(super) type Handle = *mut c_void;

/// Windows' `PROCESSENTRY32W`.
#[repr(C)]
pub(super) struct ProcessEntry {
   pub(super) size:   u32,
   usage:             u32,
   pub(super) id:     u32,
   heap:              usize,
   module:            u32,
   threads:           u32,
   pub(super) parent: u32,
   priority:          i32,
   flags:             u32,
   pub(super) name:   [u16; 260],
}

/// Windows' `MODULEENTRY32W`.
#[repr(C)]
pub(super) struct ModuleEntry {
   pub(super) size: u32,
   id:              u32,
   process:         u32,
   global_usage:    u32,
   process_usage:   u32,
   base:            *mut u8,
   base_size:       u32,
   module:          Handle,
   pub(super) name: [u16; 256],
   path:            [u16; 260],
}

#[link(name = "kernel32")]
unsafe extern "system" {
   pub(super) fn GetTickCount64() -> u64;
   pub(super) fn CloseHandle(handle: Handle) -> i32;
   pub(super) fn LoadLibraryW(path: *const u16) -> Handle;
   pub(super) fn GetModuleHandleW(name: *const u16) -> Handle;
   pub(super) fn GetProcAddress(module: Handle, name: *const u8) -> *mut c_void;

   pub(super) fn CreateToolhelp32Snapshot(what: u32, process: u32) -> Handle;
   pub(super) fn Process32FirstW(snapshot: Handle, entry: *mut ProcessEntry) -> i32;
   pub(super) fn Process32NextW(snapshot: Handle, entry: *mut ProcessEntry) -> i32;
   pub(super) fn Module32FirstW(snapshot: Handle, entry: *mut ModuleEntry) -> i32;
   pub(super) fn Module32NextW(snapshot: Handle, entry: *mut ModuleEntry) -> i32;

   pub(super) fn CreateFileMappingW(
      file: Handle,
      security: *const c_void,
      protection: u32,
      size_high: u32,
      size_low: u32,
      name: *const u16,
   ) -> Handle;
   pub(super) fn MapViewOfFile(mapping: Handle, access: u32, high: u32, low: u32, size: usize) -> *mut c_void;
   pub(super) fn UnmapViewOfFile(memory: *const c_void) -> i32;

   pub(super) fn OpenProcess(access: u32, inherit: i32, process: u32) -> Handle;
   pub(super) fn VirtualAllocEx(
      process: Handle,
      address: *const c_void,
      size: usize,
      kind: u32,
      protection: u32,
   ) -> *mut c_void;
   pub(super) fn VirtualFreeEx(process: Handle, address: *mut c_void, size: usize, kind: u32) -> i32;
   pub(super) fn WriteProcessMemory(
      process: Handle,
      address: *mut c_void,
      from: *const c_void,
      size: usize,
      written: *mut usize,
   ) -> i32;
   pub(super) fn CreateRemoteThread(
      process: Handle,
      security: *const c_void,
      stack: usize,
      start: *const c_void,
      argument: *mut c_void,
      flags: u32,
      id: *mut u32,
   ) -> Handle;
   pub(super) fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
   pub(super) fn GetExitCodeThread(thread: Handle, code: *mut u32) -> i32;
}

/// Closes the handle in the end.
pub(super) struct Owned(pub(super) Handle);

impl Owned {
   /// `None` for the two values that mean that something went wrong.
   pub(super) fn new(handle: Handle) -> Option<Self> {
      (!handle.is_null() && handle as isize != -1).then_some(Self(handle))
   }
}

impl Drop for Owned {
   fn drop(&mut self) {
      // SAFETY: nobody else has this handle.
      unsafe { CloseHandle(self.0) };
   }
}

/// Text the way Windows wants it.
pub(super) fn wide(text: &str) -> Vec<u16> {
   text.encode_utf16().chain([0]).collect()
}

/// Whether the name in one of the entries is this one.
pub(super) fn is_name(name: &[u16], wanted: &str) -> bool {
   let length = name.iter().position(|c| *c == 0).unwrap_or(name.len());
   String::from_utf16_lossy(&name[..length]).eq_ignore_ascii_case(wanted)
}
