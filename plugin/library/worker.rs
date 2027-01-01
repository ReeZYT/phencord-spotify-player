//! The thread behind the big player.

use std::time::Duration;

use super::{
   super::{
      account::OwnLogin,
      language::say_with,
      soloist,
      source::{
         Login,
         download,
      },
      together,
      worker::{
         self as player,
         hurry,
         redraw,
      },
   },
   Filter,
   Job,
   Kind,
   List,
   Load,
   MAX_SONGS,
   PAGE,
   Play,
   Shelf,
   Track,
   WAKE_UP,
   arrange,
   contents,
   details,
   devices::{
      self,
      Device,
   },
   dialog,
   edit,
   history,
   home,
   keep,
   liked,
   load,
   name,
   queue,
   radio,
   reader::Reader,
   shelf::Notice,
   shared,
   suggester::Suggester,
   web::{
      Problem,
      Web,
   },
};

/// Wait this long after a key was pressed before searching.
const TYPING: Duration = Duration::from_millis(350);
/// Something else wakes it up long before that.
const FOREVER: Duration = Duration::from_hours(1);
/// How many covers are downloaded at the same time.
const COVERS_AT_ONCE: usize = 6;

/// Spotify wants one request for every song.
const MOST_QUEUED: usize = 50;

const NO_DEVICE: &str =
   "Nothing to play on. Open Spotify somewhere, or turn on \"Play without the Spotify app\"";

/// Returns whether that worked.
pub(super) fn start(generation: u64) -> bool {
   let thread = std::thread::Builder::new()
      .name("phencord-spotify-library".to_owned())
      .spawn(move || run(generation, Web::new(Login::default()), Web::new(OwnLogin)));
   thread
      .inspect_err(|e| log::warn!("spotify player: could not start the library thread: {e}"))
      .is_ok()
}

enum Next {
   Job(Job),
   Home(home::Part),
   Devices,
   Covers(Vec<String>),
   /// Find out which songs are in it.
   Read(List),
   SaveContents,
}

/// Waits for something to do. `None` means the plugin was turned off.
/// `is_covers_turn` is there so that the home page and the covers take turns.
fn wait(generation: u64, reader: &Reader, is_covers_turn: bool) -> Option<Next> {
   let mut shared = shared();
   loop {
      if shared.generation != generation {
         return None;
      }
      if let Some(job) = shared.jobs.pop_front() {
         return Some(Next::Job(job));
      }
      let shelf = shared.shelf.as_ref();
      let until_devices = shelf.and_then(|shelf| Some(shelf.devices.as_ref()?.time_left()));
      if until_devices == Some(Duration::ZERO) {
         return Some(Next::Devices);
      }
      let mut covers = shared.shelf.as_ref().map(Shelf::missing_covers).unwrap_or_default();
      let part = shared.shelf.as_ref().and_then(|shelf| shelf.home.next());
      if let Some(part) = part.filter(|_| shared.is_open && (covers.is_empty() || !is_covers_turn)) {
         return Some(Next::Home(part));
      }
      let is_visible = shared.is_open || shelf.is_some_and(|shelf| shelf.picker.is_some());
      if is_visible && !covers.is_empty() {
         covers.truncate(COVERS_AT_ONCE);
         return Some(Next::Covers(covers));
      }
      let shelf = shared.shelf.as_mut();
      let time_left = shelf.as_ref().and_then(|shelf| Some(shelf.notice.as_ref()?.time_left()));
      if let Some((shelf, Duration::ZERO)) = shelf.zip(time_left) {
         shelf.notice = None;
         drop(shared);
         redraw(true);
         shared = self::shared();
         continue;
      }
      if shared.shelf.as_mut().is_some_and(|shelf| std::mem::take(&mut shelf.knows_more)) {
         return Some(Next::SaveContents);
      }
      let mut rest = None;
      match shared.shelf.as_ref().and_then(|shelf| reader.next(shelf)) {
         Some((Duration::ZERO, list)) => return Some(Next::Read(list)),
         Some((pause, _)) => rest = Some(pause),
         None => {},
      }
      let pause = time_left.into_iter().chain(until_devices).chain(rest).min().unwrap_or(FOREVER);
      shared = WAKE_UP
         .wait_timeout(shared, pause)
         .unwrap_or_else(std::sync::PoisonError::into_inner)
         .0;
   }
}

/// Changes what is shown, unless the plugin was turned off in the meantime.
pub(super) fn change(generation: u64, change: impl FnOnce(&mut Shelf)) {
   let mut shared = shared();
   if shared.generation != generation {
      return;
   }
   if let Some(shelf) = &mut shared.shelf {
      change(shelf);
   }
   drop(shared);
   redraw(true);
}

/// `web` goes through Discord's login and `own` through ours, if there is one.
pub(super) fn run(generation: u64, mut web: Web, mut own: Web) {
   let mut suggester = Suggester::default();
   let mut reader = Reader::default();
   let mut is_covers_turn = false;
   while let Some(next) = wait(generation, &reader, is_covers_turn) {
      is_covers_turn = matches!(next, Next::Home(_));
      match next {
         Next::Home(part) => home::load(generation, &mut web, &mut own, &mut suggester, part),
         Next::Devices => devices::load(generation, &mut web, &mut own),
         Next::Job(Job::MoveTo(device)) => devices::move_music(generation, &mut web, &mut own, &device),
         Next::Job(Job::LoadLists) => {
            load::playlists(generation, &mut web, &mut own);
            reader.try_all_again();
         },
         Next::Job(Job::LoadTracks { list, .. }) if list.kind == Kind::Radio => {
            radio::load(generation, &mut web, &mut own, &mut suggester, &list);
         },
         Next::Job(Job::LoadTracks { list, offset }) => {
            load::songs(generation, &mut web, &mut own, &list, offset);
         },
         Next::Job(Job::LoadMine(kind)) => load::mine(generation, &mut web, &mut own, kind),
         Next::Job(Job::LoadQueue(moment)) => queue::load(generation, &mut web, &mut own, &moment),
         Next::Job(Job::LoadSection { artist, release, offset }) => {
            load::section(generation, &mut web, &mut own, &artist, release, offset);
         },
         Next::Job(Job::LoadSource(link)) => load::source(generation, &mut web, &mut own, &link),
         Next::Job(Job::GoTo { track, kind, name }) => {
            load::go_to(generation, &mut web, &mut own, &track, kind, &name);
         },
         Next::Job(Job::Queue(tracks)) => queue_songs(generation, &mut web, &tracks),
         Next::Job(Job::QueueList(list)) => queue_list(generation, &mut web, &mut own, &list),
         Next::Job(Job::Search(query)) => search(generation, &mut web, &query),
         Next::Job(Job::SearchMore { query, filter, offset }) => {
            search_more(generation, &mut web, &query, filter, offset);
         },
         Next::Job(Job::Play(play)) => {
            let problem = play_it(&mut web, &mut own, &play).err().map(|problem| Notice::new(explain(&problem)));
            if problem.is_some() {
               together::stop();
            }
            // It already says who the music comes from.
            if problem.is_some() || play.since.is_none() {
               change(generation, |shelf| shelf.notice = problem);
            }
            hurry();
         },
         Next::Job(Job::Suggest(playlist)) => {
            let song = suggester.next(&mut web, &playlist);
            if let Err(problem) = song.and_then(|song| web.queue(&song)) {
               log::info!("spotify player: no suggestion: {problem:?}");
            }
         },
         Next::Job(Job::Save { tracks, lists }) => edit::save(generation, &mut own, &tracks, &lists),
         Next::Job(Job::Add { tracks, list }) => edit::add(generation, &mut own, &tracks, &list),
         Next::Job(Job::Remove { tracks, list }) => edit::remove(generation, &mut own, &tracks, &list),
         Next::Job(Job::Create { name, tracks }) => edit::create(generation, &mut own, &name, &tracks),
         Next::Job(Job::Describe { list, about, is_public }) => {
            details::describe(generation, &mut own, &list, &about, is_public);
         },
         Next::Job(Job::Paint { list, file }) => details::send_cover(generation, &mut own, &list, &file),
         Next::Job(Job::Rename { list, name }) => name::rename(generation, &mut own, &list, &name),
         Next::Job(Job::Delete(list)) => dialog::delete(generation, &mut own, &list),
         Next::Job(Job::Move { list, track, before, count }) => {
            arrange::move_song(generation, &mut own, &list, &track, before, count);
         },
         Next::Job(Job::CheckKept(list)) => keep::check(generation, &mut own, &list),
         Next::Job(Job::Keep { list, is_kept }) => keep::save(generation, &mut own, list, is_kept),
         Next::Job(Job::SaveHistory) => {
            let history = shared().shelf.as_ref().map(|shelf| shelf.history.clone());
            history::save(&history.unwrap_or_default());
         },
         Next::SaveContents => {
            let known = shared().shelf.as_ref().map(|shelf| shelf.known.clone());
            contents::save(&known.unwrap_or_default());
         },
         Next::Read(list) => reader.read_page(generation, &mut own, &mut web, &list),
         Next::Covers(urls) => load_covers(generation, &web, urls),
      }
   }
}

fn search(generation: u64, web: &mut Web, query: &str) {
   let is_outdated = || {
      let shared = shared();
      shared.generation != generation
         || shared.shelf.as_ref().is_none_or(|shelf| shelf.query != query)
   };
   std::thread::sleep(TYPING);
   if is_outdated() {
      return;
   }
   let found = web.search(query.trim());
   if let Err(problem) = &found {
      log::info!("spotify player: the search failed: {problem:?}");
   }
   if is_outdated() {
      return;
   }
   change(generation, |shelf| {
      shelf.found = match found {
         Ok(found) => Load::Ready(found),
         Err(problem) => Load::Failed(problem.text().to_owned()),
      };
   });
}

/// More of what is shown already.
fn search_more(generation: u64, web: &mut Web, query: &str, filter: Filter, offset: u64) {
   let more = web.search_more(query.trim(), filter, offset);
   change(generation, |shelf| {
      let is_same = shelf.query == query;
      let Load::Ready(found) = &mut shelf.found else {
         return;
      };
      let place = found.next.iter().position(|next| *next == (filter, offset));
      let Some(place) = place.filter(|_| is_same) else {
         return;
      };
      found.next.remove(place);
      match more {
         Ok(more) => {
            let is_new = |track: &Track| !found.tracks.iter().any(|other| other.uri == track.uri);
            let tracks: Vec<_> = more.tracks.into_iter().filter(is_new).collect();
            let lists: Vec<_> = more.lists.into_iter().filter(|list| !found.lists.contains(list)).collect();
            found.tracks.extend(tracks);
            found.lists.extend(lists);
            found.next.extend(more.next);
         },
         // What is there stays there.
         Err(problem) => log::info!("spotify player: no more results: {problem:?}"),
      }
   });
}

pub(super) fn play_it(web: &mut Web, own: &mut Web, play: &Play) -> Result<(), Problem> {
   let mut play = play.clone();
   let can_start_anywhere = play.length > 1 || play.liked.as_ref().is_some_and(|liked| !liked.is_one);
   let is_shuffled = can_start_anywhere && is_shuffled(web);
   if let Some(mut link) = play.with_link() {
      if is_shuffled {
         link.shuffle();
      }
      let result = start_music(web, &link);
      if liked::has_worked(web, &result) {
         return result;
      }
   }
   if let Some(liked) = play.liked.take_if(|liked| !liked.is_one) {
      if play.tracks.len() < MAX_SONGS {
         play = load::likes_to_play(web, own, &liked.list, is_shuffled)?;
      }
   }
   if is_shuffled {
      play.shuffle();
   }
   start_music(web, &play)
}

/// Plays in Discord if that's possible, otherwise where Spotify is open.
fn start_music(web: &mut Web, play: &Play) -> Result<(), Problem> {
   if soloist::is_ready() && devices::is_moved() {
      match play_on(web, play, None) {
         // Nothing is active there anymore.
         Err(Problem::NotFound) => {},
         result => return result,
      }
   }
   let device = if soloist::is_ready() {
      let own = web.devices().ok().and_then(|list| list.into_iter().find(Device::is_discord));
      let device = own.and_then(|device| device.id);
      if device.is_none() {
         // Spotify doesn't list our player, but we can still tell it directly.
         log::info!("spotify player: Spotify doesn't list our player");
         let link = play.context.as_ref().or(play.tracks.first());
         link.cloned().map(soloist::play_link);
         return Ok(());
      }
      device
   } else {
      None
   };
   play_on(web, play, device.as_deref())
}

fn play_on(web: &mut Web, play: &Play, device: Option<&str>) -> Result<(), Problem> {
   let mut result = web.play(play, device);
   if play.start.is_some() && matches!(result, Err(Problem::NotFound | Problem::Failed(_))) {
      // Somebody may have removed songs in the meantime.
      log::info!("spotify player: could not start with a random song: {result:?}");
      result = web.play(&Play { start: None, ..play.clone() }, device);
   }
   let fewer = PAGE as usize;
   if play.context.is_none() && play.tracks.len() > fewer && matches!(result, Err(Problem::Failed(_))) {
      log::info!("spotify player: could not play {} songs: {result:?}", play.tracks.len());
      result = web.play(&Play { tracks: play.tracks[..fewer].to_vec(), ..play.clone() }, device);
   }
   result
}

fn is_shuffled(web: &mut Web) -> bool {
   let shown = player::current().and_then(|now| now.song().shuffle);
   shown.or_else(|| web.is_shuffled()).unwrap_or(false)
}

fn explain(problem: &Problem) -> String {
   log::info!("spotify player: could not play it: {problem:?}");
   match problem {
      Problem::NotFound => NO_DEVICE.to_owned(),
      _ => problem.text().to_owned(),
   }
}

/// Plays the songs after the current one.
fn queue_songs(generation: u64, web: &mut Web, tracks: &[Track]) {
   let is_here = soloist::playing_here().is_some();
   let mut count = 0;
   let mut problem = None;
   for track in tracks.iter().take(MOST_QUEUED) {
      let result = if is_here {
         soloist::queue_link(track.uri.clone());
         Ok(())
      } else {
         web.queue(track)
      };
      if let Err(why) = result {
         problem = Some(why);
         break;
      }
      count += 1;
   }
   let text = match problem {
      Some(problem) => explain(&problem),
      None if count == 1 => "Added to queue".to_owned(),
      None => say_with("{} songs added to queue", count),
   };
   change(generation, |shelf| {
      shelf.notice = Some(Notice::new(text));
   });
}

/// The same with the songs in this list.
fn queue_list(generation: u64, web: &mut Web, own: &mut Web, list: &List) {
   match either(own, web, |web| web.tracks(list, 0)) {
      Ok(songs) if songs.items.is_empty() => {
         change(generation, |shelf| shelf.notice = Some(Notice::new("There are no songs in it")));
      },
      Ok(songs) => queue_songs(generation, web, &songs.items),
      Err(problem) => change(generation, |shelf| shelf.notice = Some(Notice::new(problem.text()))),
   }
}

/// Tries both logins, because each one can see things that the other one can't.
pub(super) fn either<T>(
   first: &mut Web,
   second: &mut Web,
   ask: impl Fn(&mut Web) -> Result<T, Problem>,
) -> Result<T, Problem> {
   ask(first).or_else(|problem| ask(second).map_err(|_| problem))
}

fn load_covers(generation: u64, web: &Web, urls: Vec<String>) {
   let agent = &web.agent;
   let files: Vec<Option<String>> = std::thread::scope(|scope| {
      let downloads: Vec<_> = urls
         .iter()
         .map(|url| scope.spawn(|| download(agent, url).ok()))
         .collect();
      let files = downloads.into_iter().map(|download| download.join().ok().flatten());
      files.collect()
   });
   change(generation, |shelf| shelf.covers.extend(urls.into_iter().zip(files)));
}
