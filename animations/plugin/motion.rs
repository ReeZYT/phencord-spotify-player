//! How something moves until it's in place.

use std::time::Duration;

/// How far away something still is, and how much of it can be seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
   /// To the right and down.
   pub(super) shift:   [f32; 2],
   pub(super) opacity: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
   Smooth,
   /// Goes a bit too far and comes back.
   Bouncy,
   Fade,
}

impl Style {
   pub(super) fn from_setting(value: &str) -> Self {
      match value {
         "bouncy" => Self::Bouncy,
         "fade" => Self::Fade,
         _ => Self::Smooth,
      }
   }
}

/// How many times as long as normal it takes.
pub(super) fn pace(setting: &str) -> f32 {
   match setting {
      "fast" => 0.65,
      "slow" => 1.7,
      _ => 1.0,
   }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Feel {
   pub(super) style: Style,
   pub(super) pace:  f32,
}

/// Where something comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Motion {
   from:     [f32; 2],
   ms:       f32,
   /// Discord fades some things itself.
   is_faded: bool,
}

const fn motion(from: [f32; 2], ms: f32) -> Motion {
   Motion { from, ms, is_faded: true }
}

pub(super) const MESSAGE: Motion = motion([0.0, 22.0], 300.0);
pub(super) const NEW_MESSAGE: Motion = motion([0.0, 26.0], 280.0);
/// Channels and direct messages come from the left, members from the right.
pub(super) const CHANNEL: Motion = motion([-22.0, 0.0], 280.0);
pub(super) const MEMBER: Motion = motion([24.0, 0.0], 280.0);
pub(super) const FRIEND: Motion = motion([0.0, 20.0], 280.0);
pub(super) const MENU_ROW: Motion = motion([-12.0, 0.0], 200.0);
/// What is around the rows, for example the names of categories.
pub(super) const AROUND: Motion = motion([0.0, 0.0], 180.0);
pub(super) const POPUP: Motion = motion([0.0, 12.0], 200.0);
pub(super) const DIALOG: Motion = Motion { from: [0.0, 16.0], ms: 240.0, is_faded: false };
pub(super) const PAGE: Motion = motion([28.0, 0.0], 280.0);

/// The fade is over after this part of the way, so nothing is still see-through when it
/// arrives.
const FADE_PART: f32 = 0.7;
/// Makes it go 10 percent too far.
const BOUNCE: f32 = 1.701_58;

impl Motion {
   /// `None` when it's in place.
   pub(super) fn after(self, elapsed: Duration, wait: Duration, feel: Feel) -> Option<Look> {
      let elapsed = elapsed.as_secs_f32() * 1000.0 / feel.pace - wait.as_secs_f32() * 1000.0;
      let part = elapsed.max(0.0) / self.ms;
      if part >= 1.0 || (feel.style == Style::Fade && !self.is_faded) {
         return None;
      }
      let left = match feel.style {
         Style::Smooth => slow_down(part),
         Style::Bouncy => bounce(part),
         Style::Fade => 0.0,
      };
      let opacity = if self.is_faded { 1.0 - slow_down((part / FADE_PART).min(1.0)) } else { 1.0 };
      Some(Look { shift: self.from.map(|from| from * left), opacity })
   }
}

/// How much of the way is left. Starts quickly and slows down at the end.
fn slow_down(part: f32) -> f32 {
   (1.0 - part).powi(3)
}

/// The same, but below zero for a while, which is too far.
fn bounce(part: f32) -> f32 {
   let left = 1.0 - part;
   (BOUNCE + 1.0) * left.powi(3) - BOUNCE * left.powi(2)
}
