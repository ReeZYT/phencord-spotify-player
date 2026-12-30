//! Changes the name of a playlist. While that happens its name in the middle is a text
//! field, so the playlist has to be open for it.

use super::{
   super::language::say_with,
   Job,
   List,
   Page,
   Shelf,
   edit::explain,
   shared,
   shelf::Notice,
   web::Web,
   worker::change,
};

/// The name that somebody types right now.
#[derive(Clone, Debug)]
pub(in super::super) struct NewName {
   list:            List,
   pub(super) text: String,
}

impl Shelf {
   /// What is in the field for the name of this list, `None` if it isn't one.
   pub(in super::super) fn new_name(&self, list: &List) -> Option<&str> {
      self.new_name.as_ref().filter(|name| name.list == *list).map(|name| name.text.as_str())
   }
}

/// For the playlist that has its menu open, or for the opened one.
pub(in super::super) fn change_name() {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return;
   };
   let opened = shelf.opened.as_ref().map(|(list, _)| list).filter(|_| shelf.page() == Page::Opened).cloned();
   let chosen = shelf.dialog.take().map(|dialog| dialog.list);
   let Some(list) = chosen.or_else(|| opened.clone()).filter(|list| shelf.can_manage(list)) else {
      return;
   };
   if shelf.new_name(&list).is_some() {
      return;
   }
   shelf.new_name = Some(NewName {
      text: list.name.clone(),
      list: list.clone(),
   });
   if opened.as_ref() != Some(&list) {
      shared.open_clicked(list);
   }
}

/// It keeps the old name. Returns whether somebody was changing it.
pub(in super::super) fn forget_name() -> bool {
   shared().shelf.as_mut().is_some_and(|shelf| shelf.new_name.take().is_some())
}

/// Nobody types there anymore.
pub(in super::super) fn save_name() {
   let mut shared = shared();
   let Some((shelf, NewName { list, text })) =
      shared.shelf.as_mut().and_then(|shelf| shelf.new_name.take().map(|name| (shelf, name)))
   else {
      return;
   };
   let name = text.trim();
   if name.is_empty() || name == list.name {
      return;
   }
   // Spotify needs a moment, the old name would be back until then.
   shelf.change_list(&list, |list| name.clone_into(&mut list.name));
   shared.add(Job::Rename {
      list,
      name: name.to_owned(),
   });
}

/// `list` still has the old name.
pub(super) fn rename(generation: u64, own: &mut Web, list: &List, name: &str) {
   let result = own.rename(list, name);
   // Otherwise it would look like there are other songs in it.
   let version = result.as_ref().ok().and_then(|()| own.version(list).ok().flatten());
   change(generation, |shelf| {
      let (now, text) = match result {
         Ok(()) => (name, say_with("It's called {} now", name)),
         Err(problem) => (list.name.as_str(), explain(&problem)),
      };
      shelf.change_list(list, |list| now.clone_into(&mut list.name));
      shelf.version_changed(list, version);
      shelf.notice = Some(Notice::new(text));
   });
}
