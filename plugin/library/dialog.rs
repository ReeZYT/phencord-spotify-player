//! The small windows for a whole playlist: how it's sorted, its menu, and what that
//! opens. `name` changes what it's called.

use super::{
   super::language::say,
   Job,
   Kind,
   List,
   Load,
   Shelf,
   edit::explain,
   shared,
   shelf::{
      Corner,
      Notice,
   },
   web::Web,
   worker::change,
};

#[derive(Clone, Debug)]
pub(in super::super) struct Dialog {
   pub(in super::super) list:   List,
   pub(in super::super) step:   Step,
   pub(in super::super) corner: Option<Corner>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) enum Step {
   Sort,
   Menu,
   /// Asks whether it really should be deleted.
   Delete,
}

impl Shelf {
   /// Whether it's a playlist of your own.
   pub(in super::super) fn can_manage(&self, list: &List) -> bool {
      list.kind == Kind::Playlist && self.can_change(list)
   }

   /// Does this with the list wherever it's shown.
   pub(super) fn change_list(&mut self, list: &List, change: impl Fn(&mut List)) {
      let lists = match &mut self.lists {
         Load::Ready(lists) => lists.iter_mut(),
         _ => Default::default(),
      };
      let opened = self.opened.iter_mut().map(|(opened, _)| opened);
      lists.chain(opened).filter(|other| *other == list).for_each(change);
   }

   /// It has another name or another order, but the same songs. So they don't have to be
   /// read again.
   pub(super) fn version_changed(&mut self, list: &List, version: Option<String>) {
      let Some(version) = version else {
         return;
      };
      let old = self.lists.ready().into_iter().flatten().find(|other| *other == list);
      let old = old.map_or_else(|| list.version.clone(), |list| list.version.clone());
      if let Some(contents) = self.known.lists.get_mut(&list.id).filter(|contents| contents.version == old) {
         contents.version.clone_from(&version);
         self.knows_more = true;
      }
      self.change_list(list, |list| list.version.clone_from(&version));
   }
}

/// Opens the window for the list at this position on the left, or for the opened one.
pub(in super::super) fn open_dialog(step: Step, position: Option<u64>, corner: Option<Corner>) {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return;
   };
   let list = match position {
      Some(position) => shelf.own().ready().and_then(|lists| lists.get(position as usize)),
      None => shelf.opened.as_ref().map(|(list, _)| list),
   };
   let list = list.filter(|list| step == Step::Sort || shelf.can_manage(list)).cloned();
   shelf.dialog = list.map(|list| Dialog { list, step, corner });
}

pub(in super::super) fn close_dialog() {
   if let Some(shelf) = &mut shared().shelf {
      shelf.dialog = None;
   }
}

/// Asks in the middle whether the playlist really should be deleted.
pub(in super::super) fn ask() {
   if let Some(dialog) = shared().shelf.as_mut().and_then(|shelf| shelf.dialog.as_mut()) {
      dialog.step = Step::Delete;
      dialog.corner = None;
   }
}

/// The question was answered.
pub(in super::super) fn confirm() {
   let mut shared = shared();
   let dialog = shared.shelf.as_mut().and_then(|shelf| shelf.dialog.take());
   if let Some(dialog) = dialog.filter(|dialog| dialog.step == Step::Delete) {
      shared.add(Job::Delete(dialog.list));
   }
}

pub(super) fn delete(generation: u64, own: &mut Web, list: &List) {
   let result = own.delete(list);
   change(generation, |shelf| {
      let text = match result {
         Ok(()) => {
            if let Load::Ready(lists) = &mut shelf.lists {
               lists.retain(|other| other != list);
            }
            shelf.opened.take_if(|(opened, _)| opened == list);
            shelf.known.lists.remove(&list.id);
            shelf.known.begun.take_if(|begun| begun.id == list.id);
            shelf.knows_more = true;
            say("Playlist deleted").to_owned()
         },
         Err(problem) => explain(&problem),
      };
      shelf.notice = Some(Notice::new(text));
   });
}
