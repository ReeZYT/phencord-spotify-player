//! The menu behind the dots on what somebody plays, in their profile. This is the only menu
//! that gets a row from us.
//!
//! Discord doesn't say what such a card is about or where it ends, so this reads the texts
//! around the dots and looks for the same in `people`. The menu doesn't say whose it is either,
//! that's why it belongs to the last click on the dots.

use std::{
   collections::{
      HashMap,
      HashSet,
   },
   sync::{
      LazyLock,
      Mutex,
      MutexGuard,
      PoisonError,
      atomic::{
         AtomicBool,
         Ordering,
      },
   },
   time::{
      Duration,
      Instant,
   },
};

use super::{
   SPEC,
   copied::Copied,
   desk::now,
   people,
   redraw,
   texts::{
      say_with,
      set_german,
   },
   view,
};
use crate::plugins::{
   api::{
      DispatchPhase,
      MouseButton,
      UiAction,
      UiMouseAction,
      UiNode,
      UiText,
      menus::{
         self,
         MenuItemSpec,
         MenuKind,
         MenuTarget,
      },
   },
   is_active,
   spotify_player::speaks_german,
};

/// The dots on it.
pub(super) const DOTS: &str = "activity-card-menu-";
/// The dots on something that somebody has played before. Their menu is another one.
pub(super) const OLD_DOTS: &str = "profile-recent-menu-";
const IS_OLD: &str = "-recent-";
/// What we call the menu, Discord has no name for it.
pub(crate) const MENU: &str = "activity-card-menu";
/// A menu opens right after the click.
const CLICK: Duration = Duration::from_secs(3);
/// Discord has closed the profile if it hasn't drawn the dots for so long.
const CLOSED: Duration = Duration::from_secs(2);
/// What is drawn together takes less time than this.
const TOGETHER: Duration = Duration::from_millis(150);
const MOST_DOTS: usize = 32;
const MOST_TEXTS: usize = 2_000;
/// A card has less texts than that, and a profile less than the other one.
const ON_A_CARD: usize = 10;
const ON_A_PROFILE: usize = 60;
/// The timer on the card can be a bit behind, in seconds.
const BEHIND: u64 = 5;

/// Where an element and everything around it is in the memory, the nearest one first. It's
/// only there to compare them, nothing reads that memory.
type Places = Vec<usize>;

struct Dots {
   places: Places,
   at:     Instant,
}

struct Text {
   places: Places,
   text:   String,
   at:     Instant,
}

/// What was drawn since the profile is open.
#[derive(Default)]
struct Drawn {
   opened: Option<Instant>,
   dots:   Vec<Dots>,
   /// A place can have more than one text, they are numbered.
   texts:  HashMap<(usize, u32), Text>,
}

/// The menu that was opened last.
struct Menu {
   copied: Copied,
   /// Of the dots that were clicked.
   places: Places,
   at:     Instant,
   /// Its rows without ours. `None` until Phencord has seen it.
   rows:   Option<HashSet<String>>,
}

static DRAWN: LazyLock<Mutex<Drawn>> = LazyLock::new(Mutex::default);
/// Whether somebody looks at a profile. Everything that Discord writes comes by here, so the
/// answer has to be quick.
static IS_READING: AtomicBool = AtomicBool::new(false);
/// What is around the dots that were drawn last, for the log.
static NAMES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static OPENED: Mutex<Option<Menu>> = Mutex::new(None);

fn lock<T>(what: &'static Mutex<T>) -> MutexGuard<'static, T> {
   what.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Discord draws the dots on a card.
pub(super) fn drawn(node: &mut UiNode<'_>) {
   let places = node.places();
   let Some(own) = places.first().copied() else {
      return;
   };
   let is_old = [node.id_name(), node.automation_id()].into_iter().flatten().any(|id| id.starts_with(OLD_DOTS) || id.contains(IS_OLD));
   let names = node.all_names();
   let numbers = names.iter().flat_map(|(name, number)| numbers_in(name).chain(*number));
   if let Some(person) = numbers.into_iter().find(|number| people::does_something(*number)) {
      people::is_on_top(person);
   }
   *lock(&NAMES) = names.into_iter().map(|(name, _)| name).collect();
   if drew(places) {
      // The texts that came before the first dots have to come again.
      redraw();
   }
   if !is_old {
      let action = UiAction::new(view::DOTS, own as u64);
      node.on_mouse_down(UiMouseAction::new(MouseButton::Left, DispatchPhase::Capture, action));
   }
}

/// The ids of Discord are long numbers.
fn numbers_in(name: &str) -> impl Iterator<Item = u64> + '_ {
   name.split(|c: char| !c.is_ascii_digit()).filter(|part| part.len() >= 15).filter_map(|part| part.parse().ok())
}

/// The names without the numbers, those would say who it is.
fn names_for_log() -> String {
   let mut names: Vec<String> = Vec::new();
   for name in lock(&NAMES).iter() {
      let name: String = name.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }).take(48).collect();
      if !names.contains(&name) && names.len() < 24 {
         names.push(name);
      }
   }
   names.join("|")
}

/// Returns whether a profile has just been opened.
pub(super) fn drew(places: Places) -> bool {
   let mut drawn = lock(&DRAWN);
   let now = Instant::now();
   let is_new = drawn.dots.iter().all(|dots| dots.at.elapsed() > CLOSED);
   if is_new {
      *drawn = Drawn { opened: Some(now), ..Drawn::default() };
      IS_READING.store(true, Ordering::Relaxed);
   }
   drawn.dots.retain(|dots| dots.places.first() != places.first());
   if drawn.dots.len() >= MOST_DOTS {
      drawn.dots.remove(0);
   }
   drawn.dots.push(Dots { places, at: now });
   is_new
}

/// Discord writes something, anywhere.
pub(super) fn read(text: &UiText<'_>) {
   if IS_READING.load(Ordering::Relaxed) {
      wrote(text.places(), text.context().text_ordinal, text.text());
   }
}

pub(super) fn wrote(places: Places, number: u32, text: &str) {
   let text = text.trim();
   let Some(own) = places.first().copied().filter(|_| !text.is_empty()) else {
      return;
   };
   let mut drawn = lock(&DRAWN);
   if drawn.dots.iter().all(|dots| dots.at.elapsed() > CLOSED) && drawn.opened.is_none_or(|at| at.elapsed() > CLOSED) {
      // What is there already stays, the menu could still be opened.
      IS_READING.store(false, Ordering::Relaxed);
      return;
   }
   let now = Instant::now();
   if drawn.texts.len() >= MOST_TEXTS {
      drawn.texts.retain(|_, text| text.at.elapsed() < CLOSED);
   }
   drawn.texts.insert((own, number), Text { places, text: text.to_owned(), at: now });
}

/// The dots on a card were clicked.
pub(super) fn opened(place: u64) {
   let drawn = lock(&DRAWN);
   let dots = drawn.dots.iter().find(|dots| dots.places.first().copied() == usize::try_from(place).ok());
   let places = dots.map(|dots| dots.places.clone()).unwrap_or_default();
   let around = dots.map(|dots| drawn.around(dots)).unwrap_or_default();
   let (all_dots, all_texts) = (drawn.dots.len(), drawn.texts.len());
   let person = people::on_top(drawn.opened);
   drop(drawn);
   let copied = whats_on(&around, person);
   let sizes: Vec<_> = around.iter().map(Vec::len).collect();
   log::info!("better rpc: menu of an activity, dots: {all_dots}, texts: {all_texts}, around: {sizes:?}, person: {}, people: {}, found: {}", person.is_some(), people::count(), copied.is_some());
   if copied.is_none() {
      log::info!("better rpc: nothing found, the dots are in {}", names_for_log());
   }
   let mut menu = lock(&OPENED);
   // One click can come twice, from the dots and from what is around them.
   let is_same = menu.as_ref().is_some_and(|menu| menu.at.elapsed() < TOGETHER && is_same(&menu.places, &places));
   if copied.is_some() || !is_same {
      *menu = copied.map(|copied| Menu { copied, places, at: Instant::now(), rows: None });
   }
}

/// Something in the dots can look like dots as well.
fn is_same(one: &Places, other: &Places) -> bool {
   let is_in = |inner: &Places, outer: &Places| outer.first().is_some_and(|place| inner.contains(place));
   is_in(one, other) || is_in(other, one)
}

impl Drawn {
   /// The texts next to the dots, and then more and more of what is around them, until there is
   /// another card in it.
   fn around(&self, dots: &Dots) -> Vec<Vec<String>> {
      let is_near = |at: Instant| at.max(dots.at) - at.min(dots.at) < TOGETHER;
      let others: Vec<_> = self.dots.iter().filter(|other| !is_same(&other.places, &dots.places) && is_near(other.at)).collect();
      let mut all: Vec<Vec<String>> = Vec::new();
      for place in &dots.places {
         if others.iter().any(|other| other.places.contains(place)) {
            break;
         }
         let inside = self.texts.values().filter(|text| text.places.contains(place));
         // Something that Discord hasn't drawn again is older than the dots.
         let (near, old): (Vec<_>, Vec<_>) = inside.partition(|text| is_near(text.at));
         let texts = if near.len() > 1 { near } else { [near, old].concat() };
         if texts.len() > ON_A_PROFILE {
            break;
         }
         if all.last().map_or(0, Vec::len) != texts.len() {
            all.push(texts.into_iter().map(|text| text.text.clone()).collect());
         }
      }
      all
   }
}

/// The activity with these texts. The ones that are nearer to the dots win.
fn whats_on(around: &[Vec<String>], person: Option<u64>) -> Option<Copied> {
   let everything = people::everything();
   let mut best: Option<(u32, &Copied)> = None;
   for texts in around {
      for (user, copied) in &everything {
         let points = points(copied, texts, person == Some(*user));
         if let Some(points) = points.filter(|points| best.is_none_or(|(most, _)| *points > most)) {
            best = Some((points, copied));
         }
      }
   }
   // If the texts can't be read, the person still says it, as long as it's only one thing.
   let mut own = everything.iter().filter(|(user, _)| person == Some(*user)).map(|(_, copied)| copied);
   let only = own.next().filter(|_| own.next().is_none());
   best.map(|(_, copied)| copied).or(only).cloned()
}

/// How sure it is that the texts are about this. `None` if they aren't.
fn points(copied: &Copied, texts: &[String], is_on_top: bool) -> Option<u32> {
   let has = |line: &str| texts.iter().any(|text| text.contains(line));
   let activity = &copied.activity;
   if !has(&activity.name) {
      return None;
   }
   let lines = [&activity.details, &activity.state].into_iter().filter(|line| !line.is_empty());
   let (found, missing): (Vec<_>, Vec<_>) = lines.partition(|line| has(line));
   // The lines can change while the menu opens, but then it has to be the same person.
   if !missing.is_empty() && !is_on_top {
      return None;
   }
   let is_exact = texts.contains(&activity.name);
   let is_same_time = copied.started.is_some_and(|started| {
      let seconds = now().saturating_sub(started) / 1000;
      texts.iter().filter_map(|text| seconds_of(text)).any(|shown| shown.abs_diff(seconds) <= BEHIND)
   });
   // There are many names in a profile, also of what somebody has played before.
   if texts.len() > ON_A_CARD && !is_on_top && !is_same_time {
      return None;
   }
   Some(found.len() as u32 * 3 + u32::from(is_on_top) * 2 + u32::from(is_exact) * 4 + u32::from(is_same_time) * 8)
}

/// Of a timer like `9:20:13`.
fn seconds_of(text: &str) -> Option<u64> {
   let parts: Vec<u64> = text.trim().split(':').map(|part| part.parse().ok()).collect::<Option<_>>()?;
   matches!(parts.len(), 2 | 3).then(|| parts.into_iter().fold(0, |all, part| all * 60 + part))
}

/// Whether these are the rows of the menu of a card. Phencord asks this again and again while
/// a menu is open, so the answer has to stay the same until it's closed.
#[cfg_attr(any(test, not(target_os = "windows")), allow(dead_code))]
pub(crate) fn is_card_menu(rows: &HashSet<String>) -> bool {
   is_active(SPEC.id) && is_opened(rows)
}

pub(super) fn is_opened(rows: &HashSet<String>) -> bool {
   let mut opened = lock(&OPENED);
   let Some(menu) = opened.as_mut().filter(|_| !rows.is_empty()) else {
      return false;
   };
   match &menu.rows {
      Some(known) => known == rows,
      None => {
         let is_new = menu.at.elapsed() < CLICK;
         if is_new {
            menu.rows = Some(rows.clone());
         }
         is_new
      },
   }
}

pub(super) fn add_to_menus() {
   // No other plugin does something in a menu of a role without a role.
   menus::register_contributor(SPEC.id, &[MenuKind::Role], rows);
}

pub(super) fn leave_menus() {
   menus::unregister_plugin(SPEC.id);
   *lock(&DRAWN) = Drawn::default();
   IS_READING.store(false, Ordering::Relaxed);
   *lock(&OPENED) = None;
}

pub(super) fn rows(target: &MenuTarget) -> Vec<MenuItemSpec> {
   if target.kind != MenuKind::Role || target.menu_id.as_deref() != Some(MENU) {
      return Vec::new();
   }
   let Some(copied) = lock(&OPENED).as_ref().map(|menu| menu.copied.clone()) else {
      return Vec::new();
   };
   set_german(speaks_german());
   let label = say_with("Save {} as preset", &copied.activity.title);
   vec![MenuItemSpec::new("phencord-rpc-keep", label, Some("Download"), move |_| people::keep(copied.clone()))]
}
