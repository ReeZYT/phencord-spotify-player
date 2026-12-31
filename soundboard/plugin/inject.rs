//! Finds the programs that Discord uses for voice and loads the mixer there. Nothing of
//! Discord is changed on the disk, it's all gone when Discord is closed.

use std::{
   io::{
      self,
      ErrorKind,
   },
   mem::size_of,
   ptr,
};

use super::windows::{
   CreateRemoteThread,
   CreateToolhelp32Snapshot,
   GetExitCodeThread,
   GetModuleHandleW,
   GetProcAddress,
   LoadLibraryW,
   Module32FirstW,
   Module32NextW,
   ModuleEntry,
   OpenProcess,
   Owned,
   Process32FirstW,
   Process32NextW,
   ProcessEntry,
   VirtualAllocEx,
   VirtualFreeEx,
   WaitForSingleObject,
   WriteProcessMemory,
   is_name,
   wide,
};

/// Discord's program for voice. Some versions do it without another program.
const PROGRAM: &str = "discord_media.exe";
/// The part of Discord that knows the microphone.
const LIBRARY: &str = "discord_media_core.dll";

const SNAPSHOT_PROCESSES: u32 = 2;
const SNAPSHOT_MODULES: u32 = 8;
/// To start a thread, to look at the program, and to read and write its memory.
const ACCESS: u32 = 0x0002 | 0x0008 | 0x0010 | 0x0020 | 0x0400;
const COMMIT_AND_RESERVE: u32 = 0x3000;
const RELEASE: u32 = 0x8000;
const READ_WRITE: u32 = 4;
const WAIT_MS: u32 = 5_000;

/// Ids of the programs where voice runs right now.
pub(super) fn voice_programs() -> Vec<u32> {
   let own = std::process::id();
   let mut found = children_of(own);
   found.push(own);
   found.retain(|process| has_library(*process));
   found
}

fn children_of(parent: u32) -> Vec<u32> {
   // SAFETY: `ProcessEntry` is what Windows expects, and zeros are valid for it. It lives
   // for all of the calls.
   unsafe {
      let Some(snapshot) = Owned::new(CreateToolhelp32Snapshot(SNAPSHOT_PROCESSES, 0)) else {
         return Vec::new();
      };
      let mut entry = std::mem::zeroed::<ProcessEntry>();
      entry.size = size_of::<ProcessEntry>() as u32;
      let mut found = Vec::new();
      let mut is_there = Process32FirstW(snapshot.0, &raw mut entry) != 0;
      while is_there {
         if entry.parent == parent && is_name(&entry.name, PROGRAM) {
            found.push(entry.id);
         }
         is_there = Process32NextW(snapshot.0, &raw mut entry) != 0;
      }
      found
   }
}

fn has_library(process: u32) -> bool {
   // SAFETY: the same as above with `ModuleEntry`.
   unsafe {
      let Some(snapshot) = Owned::new(CreateToolhelp32Snapshot(SNAPSHOT_MODULES, process)) else {
         return false;
      };
      let mut entry = std::mem::zeroed::<ModuleEntry>();
      entry.size = size_of::<ModuleEntry>() as u32;
      let mut is_there = Module32FirstW(snapshot.0, &raw mut entry) != 0;
      while is_there {
         if is_name(&entry.name, LIBRARY) {
            return true;
         }
         is_there = Module32NextW(snapshot.0, &raw mut entry) != 0;
      }
      false
   }
}

/// Makes the program load the library at `path`.
pub(super) fn load(process: u32, path: &str) -> io::Result<()> {
   let path = wide(path);
   if process == std::process::id() {
      // SAFETY: `path` ends with a zero, and the library is our own one.
      return if unsafe { LoadLibraryW(path.as_ptr()) }.is_null() {
         Err(io::Error::last_os_error())
      } else {
         Ok(())
      };
   }
   let size = size_of_val(path.as_slice());
   // SAFETY: `kernel32.dll` is at the same place in every program, so `start` is valid
   // there too. It gets a copy of `path` in the memory of that program.
   unsafe {
      let kernel = GetModuleHandleW(wide("kernel32.dll").as_ptr());
      let start = GetProcAddress(kernel, c"LoadLibraryW".as_ptr().cast());
      let program = Owned::new(OpenProcess(ACCESS, 0, process)).ok_or_else(io::Error::last_os_error)?;
      let copy = VirtualAllocEx(program.0, ptr::null(), size, COMMIT_AND_RESERVE, READ_WRITE);
      if start.is_null() || copy.is_null() {
         return Err(io::Error::last_os_error());
      }
      if WriteProcessMemory(program.0, copy, path.as_ptr().cast(), size, ptr::null_mut()) == 0 {
         return Err(io::Error::last_os_error());
      }
      let thread = CreateRemoteThread(program.0, ptr::null(), 0, start, copy, 0, ptr::null_mut());
      let thread = Owned::new(thread).ok_or_else(io::Error::last_os_error)?;
      if WaitForSingleObject(thread.0, WAIT_MS) != 0 {
         // It may still read the path, so that stays there.
         return Err(ErrorKind::TimedOut.into());
      }
      VirtualFreeEx(program.0, copy, 0, RELEASE);
      let mut module = 0;
      GetExitCodeThread(thread.0, &raw mut module);
      if module == 0 {
         return Err(io::Error::other("Discord's voice program doesn't want to load it"));
      }
   }
   Ok(())
}
