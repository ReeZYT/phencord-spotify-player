//! Stands in for `windows.rs` everywhere else, so the rest still compiles there.

use super::super::{
   state::Song,
   worker::Command,
};

pub(super) struct Windows;

impl Windows {
   pub(super) fn connect() -> Result<Self, &'static str> {
      Err("only works on Windows")
   }

   pub(super) fn poll(&mut self) -> Result<Option<Song>, &'static str> {
      Ok(None)
   }

   pub(super) fn run(&self, _command: Command) -> Result<(), &'static str> {
      Ok(())
   }
}

pub(in super::super) fn open(_link: &str) {}

pub(in super::super) fn languages() -> Vec<String> {
   Vec::new()
}
