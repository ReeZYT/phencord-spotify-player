//! Finds the place in Discord where the microphone is ready to be sent.
//!
//! At this point noise suppression, Krisp and the automatic volume are done, and
//! Discord has just decided whether you are speaking. Everything after it only
//! packs and sends the sound.

/// The code around that place, `None` is a byte that changes with every version.
/// It has to match exactly: if Discord changes anything here we'd rather do nothing.
const CODE: &str = "
   40 84 ff 75 ??
   48 8b 86 ?? ?? ?? ??
   0f b6 88 ?? ?? ?? ??
   80 f9 01 75 ??
   0f b6 90 ?? ?? ?? ??
   8b 88 ?? ?? ?? ??
   84 d2 74 ??
   89 c8
   ba cd cc cc cc
   48 0f af c2
   48 c1 e8 23
   69 c9 cd cc cc cc
   d1 c9
   81 f9 9a 99 99 19
   83 d8 ff
   eb ??
   f3 0f 10 80 ?? ?? ?? ??
   f3 0f 10 8d ?? ?? ?? ??
   0f 2e c8
   8b 88 ?? ?? ?? ??
   77 ??
   8b 86 ?? ?? ?? ??
   85 c0
   0f 84 ?? ?? ?? ??
   ff c8
   41 b5 01
   89 86 ?? ?? ?? ??
   48 8b 86 ?? ?? ?? ??
   48 8b 50 10
   48 8b 8e ?? ?? ?? ??
   48 09 ca
   48 8b 95 ?? ?? ?? ??
   0f 84 ?? ?? ?? ??
   48 3b 56 50
   0f 87";

/// From the start of [`CODE`] to the instruction that we replace.
const PLACE: usize = 0x7f;
/// To the position of the block's length, relative to `rbp`.
const LENGTH: usize = 0x97;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
   /// Position in the code.
   pub offset: usize,
   /// Where the function keeps the length of the block, relative to `rbp`.
   pub length: i32,
}

/// `None` if it's not there or there are several.
pub fn find(code: &[u8]) -> Option<Place> {
   let wanted: Vec<Option<u8>> =
      CODE.split_whitespace().map(|byte| u8::from_str_radix(byte, 16).ok()).collect();
   let start = [0x40, 0x84, 0xff, 0x75];
   let mut found = code.windows(wanted.len()).enumerate().filter(|(_, part)| {
      part[..4] == start && wanted.iter().zip(*part).all(|(wanted, byte)| wanted.is_none_or(|wanted| wanted == *byte))
   });
   let (index, part) = found.next()?;
   if found.next().is_some() {
      return None;
   }
   Some(Place {
      offset: index + PLACE,
      length: i32::from_le_bytes(part[LENGTH..LENGTH + 4].try_into().ok()?),
   })
}
