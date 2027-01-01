//! The small windows for a whole playlist: how it's sorted, its menu, and what that
//! opens. `name` changes what it's called, and `details` the rest. Lists of others have a
//! shorter menu.

use super::{
   super::{
      language::say,
      preferences,
   },
   Details,
   Item,
   Job,
   Kind,
   List,
   Load,
   OwnSort,
   Shelf,
   SortBy,
   edit::explain,
   menu::web_link,
   play::play_all,
   shared,
   shelf::{
      Corner,
      Notice,
   },
   web::Web,
   worker::change,
};

/// What can be done with a whole list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum ListChoice {
   Play,
   Queue,
   /// Saves it, or follows it. Also takes that back.
   Keep,
   Pin,
   Rename,
   Details,
   Copy,
   Delete,
}

impl ListChoice {
   pub(in super::super) const ALL: [Self; 8] = [
      Self::Play,
      Self::Queue,
      Self::Keep,
      Self::Pin,
      Self::Rename,
      Self::Details,
      Self::Copy,
      Self::Delete,
   ];
}

/// Which list was clicked.
#[derive(Clone, Copy, Debug)]
pub(in super::super) enum ListTarget {
   Opened,
   /// Position on the left.
   Own(u64),
   /// Position in the middle, see [`Shelf::results`].
   Found(u64),
   /// On the home page or in the recent searches, see [`super::place`].
   Item(u64),
}

#[derive(Clone, Debug)]
pub(in super::super) struct Dialog {
   pub(in super::super) list:   List,
   pub(in super::super) step:   Step,
   pub(in super::super) corner: Option<Corner>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in super::super) enum Step {
   Sort,
   /// The order of your lists on the left.
   SortOwn,
   Menu,
   /// Changes the description and so on.
   Details(Details),
   /// Asks whether it really should be deleted.
   Delete,
}

impl Shelf {
   /// Whether it's a playlist of your own.
   pub(in super::super) fn can_manage(&self, list: &List) -> bool {
      list.kind == Kind::Playlist && self.can_change(list)
   }

   /// Whether the choice is in the menu of this list.
   pub(in super::super) fn has_list_choice(&self, list: &List, choice: ListChoice) -> bool {
      match choice {
         ListChoice::Play => list.kind != Kind::Radio,
         ListChoice::Queue => matches!(list.kind, Kind::Liked | Kind::Playlist | Kind::Album),
         ListChoice::Keep => self.can_keep(list),
         ListChoice::Pin => list.pin().is_some() && self.is_own(list),
         ListChoice::Copy => list.uri().is_some(),
         ListChoice::Rename | ListChoice::Details | ListChoice::Delete => self.can_manage(list),
      }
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

/// Opens the window for this list. `corner` gets how many rows there are.
pub(in super::super) fn open_dialog(step: Step, target: ListTarget, corner: impl FnOnce(usize) -> Option<Corner>) {
   let mut shared = shared();
   let Some(shelf) = &mut shared.shelf else {
      return;
   };
   let list = match target {
      ListTarget::Own(position) => shelf.own().ready().and_then(|lists| lists.get(position as usize)),
      ListTarget::Found(position) => shelf.result(position),
      ListTarget::Item(place) => {
         match shelf.item(place) {
            Some(Item::List(list)) => Some(list),
            _ => None,
         }
      },
      ListTarget::Opened => shelf.opened.as_ref().map(|(list, _)| list),
   };
   let list = match (list, &step) {
      // This one isn't about a list.
      (_, Step::SortOwn) => Some(List::new(Kind::Liked, "", "")),
      (list, _) => list.cloned(),
   };
   let Some(list) = list else {
      return;
   };
   let rows = match &step {
      Step::Sort => SortBy::ALL.len(),
      Step::SortOwn => OwnSort::ALL.len(),
      _ => ListChoice::ALL.into_iter().filter(|&choice| shelf.has_list_choice(&list, choice)).count(),
   };
   let wants_to_know = step == Step::Menu && shelf.can_keep(&list) && shelf.is_kept(&list).is_none();
   let job = wants_to_know.then(|| Job::CheckKept(list.clone()));
   shelf.dialog = Some(Dialog {
      list,
      step,
      corner: corner(rows),
   });
   if let Some(job) = job {
      shared.add(job);
   }
}

/// Does what was clicked in the menu of a list. Returns the link that should be copied.
pub(in super::super) fn choose_for_list(choice: ListChoice) -> Option<String> {
   let mut shared = shared();
   let shelf = shared.shelf.as_mut()?;
   let list = shelf.dialog.take()?.list;
   if !shelf.has_list_choice(&list, choice) {
      return None;
   }
   let job = match choice {
      ListChoice::Play => {
         drop(shared);
         let job = play_all(&list);
         super::shared().add(job);
         return None;
      },
      ListChoice::Queue => Job::QueueList(list),
      ListChoice::Keep => {
         Job::Keep {
            is_kept: !shelf.is_kept(&list)?,
            list,
         }
      },
      ListChoice::Pin => {
         preferences::pin(&list.pin()?);
         return None;
      },
      ListChoice::Copy => return web_link(&list.uri()?),
      // They need more than a click, see `change_details` and so on.
      ListChoice::Rename | ListChoice::Details | ListChoice::Delete => return None,
   };
   shared.add(job);
   None
}

/// Shows the window for the description of the list that has its menu open.
pub(in super::super) fn change_details() {
   if let Some(dialog) = shared().shelf.as_mut().and_then(|shelf| shelf.dialog.as_mut()) {
      dialog.step = Step::Details(Details::new(&dialog.list));
      dialog.corner = None;
   }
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
            shelf.forget_spots_of(list);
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
