//! Puts the sounds of the soundboard into your microphone.
//!
//! Discord has its own program for voice, `discord_media.exe`, and the soundboard
//! can't reach into it. So it loads this small library there.
//!
//! - `shared` is the memory where the sounds come from
//! - `find` looks for the right place in Discord's code
//! - `hook` adds the sounds there

mod find;
#[cfg(all(target_os = "windows", target_arch = "x86_64"))] mod hook;
#[allow(dead_code)] mod shared; // the soundboard uses the rest
#[cfg(test)] mod tests;
#[cfg(target_os = "windows")] mod windows;

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
mod start {
   use std::{
      ffi::c_void,
      sync::atomic::Ordering,
      thread::sleep,
      time::Duration,
   };

   use crate::{
      find::find,
      hook::install,
      shared::{
         FAILED,
         READY,
         Shared,
         UNKNOWN_DISCORD,
      },
      windows::{
         DisableThreadLibraryCalls,
         GetCurrentProcessId,
         GetModuleHandleW,
         MapViewOfFile,
         OpenFileMappingW,
         wide,
      },
   };

   const DLL_PROCESS_ATTACH: u32 = 1;
   const FILE_MAP_WRITE: u32 = 2;
   const MODULE: &str = "discord_media_core.dll";
   /// Seconds until Discord's library has to be there.
   const PATIENCE: usize = 30;

   #[unsafe(no_mangle)]
   extern "system" fn DllMain(module: *mut c_void, reason: u32, _: *mut c_void) -> i32 {
      if reason == DLL_PROCESS_ATTACH {
         // SAFETY: `module` is this library.
         unsafe { DisableThreadLibraryCalls(module) };
         let _ = std::thread::Builder::new().name("soundboard".to_owned()).spawn(run);
      }
      1
   }

   fn run() {
      let Some(shared) = open() else {
         return;
      };
      let status = (0..PATIENCE)
         .find_map(|_| {
            let code = code();
            if code.is_none() {
               sleep(Duration::from_secs(1));
            }
            code
         })
         .map_or(FAILED, |code| {
            let Some(place) = find(code) else {
               return UNKNOWN_DISCORD;
            };
            // SAFETY: `place` is in `code`, and the memory is never closed.
            if unsafe { install(code.as_ptr() as usize, place, shared) } { READY } else { FAILED }
         });
      // SAFETY: as above.
      unsafe { &*shared }.status.store(status, Ordering::Release);
   }

   /// The soundboard has made this memory before it loaded us.
   fn open() -> Option<*mut Shared> {
      // SAFETY: the name lives for the call, and a mapping that can't be opened is null.
      unsafe {
         let name = wide(&format!("Local\\phencord-soundboard-{}", GetCurrentProcessId()));
         let mapping = OpenFileMappingW(FILE_MAP_WRITE, 0, name.as_ptr());
         if mapping.is_null() {
            return None;
         }
         let memory = MapViewOfFile(mapping, FILE_MAP_WRITE, 0, 0, size_of::<Shared>());
         (!memory.is_null()).then_some(memory.cast())
      }
   }

   /// The code of Discord's library, `None` until it's loaded.
   fn code() -> Option<&'static [u8]> {
      // SAFETY: Windows has checked these headers when it loaded the library, and
      // Discord never unloads it.
      unsafe {
         let base = GetModuleHandleW(wide(MODULE).as_ptr()).cast::<u8>();
         if base.is_null() {
            return None;
         }
         let header = base.add(base.add(0x3C).cast::<u32>().read_unaligned() as usize);
         let sections = header.add(24 + header.add(20).cast::<u16>().read_unaligned() as usize);
         let count = header.add(6).cast::<u16>().read_unaligned() as usize;
         let text = (0..count).map(|index| sections.add(40 * index)).find(|section| {
            std::slice::from_raw_parts(*section, 8) == b".text\0\0\0"
         })?;
         let size = text.add(8).cast::<u32>().read_unaligned() as usize;
         let start = text.add(12).cast::<u32>().read_unaligned() as usize;
         Some(std::slice::from_raw_parts(base.add(start), size))
      }
   }
}
