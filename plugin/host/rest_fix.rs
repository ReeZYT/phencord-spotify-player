//! Discord got a new field in the options of its requests at some point before
//! 2.0.102204. Phencord 0.3.13 doesn't know that yet, so everything behind it is
//! off by 0x18 bytes and requests of plugins get a timeout of 0 seconds.
//!
//! `hook.sh` adds this as a submodule of Phencord's `actions::rest`, but only
//! while Phencord still has the old size in there.

/// The new size of the options is 0x2B8 bytes, it was 0x2A0 before.
type Options = [u64; 0x57];

const NEW_FIELD: usize = 0x210;
/// An unset timeout, that's where they are now.
const NO_TIMEOUT: u64 = u32::MAX as u64;
const TIMEOUTS: [usize; 3] = [0x230, 0x240, 0x250];
const OLD_TIMEOUTS: [usize; 3] = [0x218, 0x228, 0x238];

/// Length of the function that frees the options.
const DROP_FN_LEN: usize = 0x230;

/// Moves the default values to where this version of Discord expects them.
///
/// # Safety
/// `drop_fn` has to be the address of Discord's function that frees `options`.
pub(super) unsafe fn update(options: &mut Options, drop_fn: usize) {
   // SAFETY: that's code of the running Discord, it's always readable.
   let code = unsafe { std::slice::from_raw_parts(drop_fn as *const u8, DROP_FN_LEN) };
   if has_new_field(code) {
      move_defaults(options);
   }
}

/// The new field has to be freed too, so look for `cmp qword ptr [_ + 0x210], -1`.
fn has_new_field(code: &[u8]) -> bool {
   let [low, high, ..] = NEW_FIELD.to_le_bytes();
   code
      .windows(5)
      .any(|bytes| bytes == [low, high, 0, 0, 0xFF])
}

fn move_defaults(options: &mut Options) {
   for offset in OLD_TIMEOUTS {
      options[offset / 8] = 0;
   }
   options[NEW_FIELD / 8] = u64::MAX;
   for offset in TIMEOUTS {
      options[offset / 8] = NO_TIMEOUT;
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn knows_which_discord_it_is() {
      let new = [0x90, 0x48, 0x83, 0xB9, 0x10, 0x02, 0x00, 0x00, 0xFF, 0x74, 0x12];
      let old = [0x90, 0x48, 0x83, 0xB8, 0xF8, 0x01, 0x00, 0x00, 0xFF, 0x74, 0x12];
      assert!(has_new_field(&new));
      assert!(!has_new_field(&old));
   }

   /// Compared with what Discord 2.0.102204 itself puts in there.
   #[test]
   fn has_the_same_defaults_as_discord() {
      let mut options = [0; 0x57];
      super::super::init_default_request_options(&mut options);
      move_defaults(&mut options);
      let set: Vec<(usize, u64)> = options
         .iter()
         .enumerate()
         .filter(|(_, value)| **value != 0)
         .map(|(i, value)| (i * 8, *value))
         .collect();
      const NONE: u64 = u64::MAX;
      assert_eq!(set, [
         (0x000, 2),
         (0x0B0, NONE),
         (0x0D8, 8),
         (0x0F0, 8),
         (0x100, NONE),
         (0x148, NONE),
         (0x160, NONE),
         (0x178, NONE),
         (0x1B0, NONE),
         (0x1E0, NONE),
         (0x1F8, NONE),
         (0x210, NONE),
         (0x230, NO_TIMEOUT),
         (0x240, NO_TIMEOUT),
         (0x250, NO_TIMEOUT),
      ]);
   }
}
