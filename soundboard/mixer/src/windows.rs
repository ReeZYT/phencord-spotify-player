//! What we need from Windows.

use std::ffi::c_void;

#[link(name = "kernel32")]
unsafe extern "system" {
   pub fn GetModuleHandleW(name: *const u16) -> *mut c_void;
   pub fn GetCurrentProcess() -> *mut c_void;
   pub fn GetCurrentProcessId() -> u32;
   pub fn GetTickCount64() -> u64;
   pub fn VirtualAlloc(address: *const c_void, size: usize, kind: u32, protection: u32) -> *mut c_void;
   pub fn VirtualProtect(address: *mut c_void, size: usize, protection: u32, before: *mut u32) -> i32;
   pub fn FlushInstructionCache(process: *mut c_void, address: *const c_void, size: usize) -> i32;
   pub fn OpenFileMappingW(access: u32, inherit: i32, name: *const u16) -> *mut c_void;
   pub fn MapViewOfFile(mapping: *mut c_void, access: u32, high: u32, low: u32, size: usize) -> *mut c_void;
   pub fn DisableThreadLibraryCalls(module: *mut c_void) -> i32;
}

/// Text the way Windows wants it.
pub fn wide(text: &str) -> Vec<u16> {
   text.encode_utf16().chain([0]).collect()
}
