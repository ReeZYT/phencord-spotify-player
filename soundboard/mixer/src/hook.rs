//! Lets Discord call us for every block of the microphone.

use std::{
   ffi::c_void,
   ptr,
   sync::atomic::{
      AtomicPtr,
      AtomicU64,
      Ordering,
   },
};

use crate::{
   find::Place,
   shared::Shared,
   windows::{
      FlushInstructionCache,
      GetCurrentProcess,
      GetTickCount64,
      VirtualAlloc,
      VirtualProtect,
   },
};

const MEM_COMMIT_RESERVE: u32 = 0x3000;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
/// Length of the instruction that we replace.
const REPLACED: usize = 7;
/// Of the jump that we put there.
const JUMP: usize = 5;
/// Discord always works on 10 ms.
const FRAMES: usize = crate::shared::RATE / 100;

static SHARED: AtomicPtr<Shared> = AtomicPtr::new(ptr::null_mut());

/// The start of what Discord knows about the microphone.
#[repr(C)]
struct Microphone {
   unknown: [usize; 9],
   samples: *mut f32,
   count:   usize,
}

/// Our jump lands here. `is_speaking` is what Discord has decided, and what we
/// return replaces it.
unsafe extern "system" fn on_block(microphone: *const Microphone, count: usize, is_muted: u8, is_speaking: u8) -> u8 {
   let shared = SHARED.load(Ordering::Acquire);
   if shared.is_null() || microphone.is_null() {
      return is_speaking;
   }
   // SAFETY: Discord uses the same memory right after this, on this thread. `shared`
   // stays for as long as the process runs.
   let (shared, microphone) = unsafe { (&*shared, &*microphone) };
   let channels = count / FRAMES;
   if microphone.samples.is_null() || count > microphone.count || count != channels * FRAMES || !(1..=2).contains(&channels) {
      return is_speaking;
   }
   // SAFETY: Discord has just filled that many samples.
   let block = unsafe { std::slice::from_raw_parts_mut(microphone.samples, count) };
   // SAFETY: has no requirements.
   let now = unsafe { GetTickCount64() };
   if shared.mix_into(block, channels, is_muted != 0, now) { 1 } else { is_speaking }
}

/// Saves what Discord needs, calls [`on_block`], and then does what was there before.
fn detour(place: Place, replaced: &[u8], back: usize) -> Vec<u8> {
   let mut code = Vec::with_capacity(160);
   // pushfq, then rax, rcx, rdx and r8 to r11
   code.extend([0x9C, 0x50, 0x51, 0x52, 0x41, 0x50, 0x41, 0x51, 0x41, 0x52, 0x41, 0x53]);
   // sub rsp, 0x80
   code.extend([0x48, 0x81, 0xEC, 0x80, 0, 0, 0]);
   let xmm = |store: u8| (0..6_u8).flat_map(move |index| [0x0F, store, 0x44 | index << 3, 0x24, 0x20 + 16 * index]);
   code.extend(xmm(0x11));
   // mov rcx, rsi
   code.extend([0x48, 0x89, 0xF1]);
   // mov rdx, [rbp + length]
   code.extend([0x48, 0x8B, 0x95]);
   code.extend(place.length.to_le_bytes());
   // movzx r8d, dil and movzx r9d, r13b
   code.extend([0x44, 0x0F, 0xB6, 0xC7, 0x45, 0x0F, 0xB6, 0xCD]);
   // mov rax, on_block and call rax
   code.extend([0x48, 0xB8]);
   code.extend((on_block as *const () as u64).to_le_bytes());
   code.extend([0xFF, 0xD0]);
   // mov r13b, al
   code.extend([0x41, 0x88, 0xC5]);
   code.extend(xmm(0x10));
   // add rsp, 0x80, and everything in reverse
   code.extend([0x48, 0x81, 0xC4, 0x80, 0, 0, 0]);
   code.extend([0x41, 0x5B, 0x41, 0x5A, 0x41, 0x59, 0x41, 0x58, 0x5A, 0x59, 0x58, 0x9D]);
   code.extend(replaced);
   // jmp [the address after it]
   code.extend([0xFF, 0x25, 0, 0, 0, 0]);
   code.extend((back as u64).to_le_bytes());
   code
}

/// Memory that a short jump from `target` can reach.
fn memory_near(target: usize) -> Option<*mut c_void> {
   const STEP: usize = 0x1_0000;
   const REACH: usize = 0x7000_0000;
   let start = target & !(STEP - 1);
   (1..REACH / STEP).flat_map(|step| [start.checked_sub(step * STEP), start.checked_add(step * STEP)]).flatten().find_map(|address| {
      // SAFETY: asks for new memory, it fails if something is there.
      let memory = unsafe { VirtualAlloc(address as *const c_void, 4096, MEM_COMMIT_RESERVE, PAGE_READWRITE) };
      (!memory.is_null()).then_some(memory)
   })
}

/// Returns whether it worked. Nothing is changed otherwise.
///
/// # Safety
/// `place` must come from `find` with the code that starts at `code`, and `shared`
/// must stay forever.
pub unsafe fn install(code: usize, place: Place, shared: *mut Shared) -> bool {
   let target = code + place.offset;
   // All of it is replaced at once, another thread may be right there.
   if target % 64 + 8 > 64 {
      return false;
   }
   // SAFETY: `find` has seen these bytes.
   let replaced = unsafe { std::slice::from_raw_parts(target as *const u8, REPLACED) };
   let detour = detour(place, replaced, target + REPLACED);
   let Some(memory) = memory_near(target) else {
      return false;
   };
   let Ok(distance) = i32::try_from(memory as isize - (target + JUMP) as isize) else {
      return false;
   };
   let mut before = 0;
   // SAFETY: `memory` is new and large enough. The 8 bytes at `target` are in one
   // cache line, so every thread sees either the old or the new instruction.
   unsafe {
      ptr::copy_nonoverlapping(detour.as_ptr(), memory.cast(), detour.len());
      if VirtualProtect(memory, 4096, PAGE_EXECUTE_READ, &raw mut before) == 0 {
         return false;
      }
      FlushInstructionCache(GetCurrentProcess(), memory, detour.len());
      if VirtualProtect(target as *mut c_void, 8, PAGE_EXECUTE_READWRITE, &raw mut before) == 0 {
         return false;
      }
      SHARED.store(shared, Ordering::Release);
      let mut bytes = ptr::read_unaligned(target as *const [u8; 8]);
      bytes[0] = 0xE9;
      bytes[1..JUMP].copy_from_slice(&distance.to_le_bytes());
      swap(target as *mut u64, u64::from_le_bytes(bytes));
      let mut ignored = 0;
      VirtualProtect(target as *mut c_void, 8, before, &raw mut ignored);
      FlushInstructionCache(GetCurrentProcess(), target as *const c_void, 8);
   }
   true
}

/// Writes all 8 bytes at once, also if the address isn't a multiple of 8.
///
/// # Safety
/// `target` must be writable.
unsafe fn swap(target: *mut u64, value: u64) {
   if target.is_aligned() {
      // SAFETY: see above.
      unsafe { AtomicU64::from_ptr(target) }.store(value, Ordering::SeqCst);
      return;
   }
   // SAFETY: see above, this instruction can do that at every address.
   unsafe { std::arch::asm!("xchg [{}], {}", in(reg) target, inout(reg) value => _, options(nostack, preserves_flags)) };
}
