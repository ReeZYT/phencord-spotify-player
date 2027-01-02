//! What others can see, and what Discord allows in it.

use phencord_sdk::types_v2_system::{
   CustomRpcSnapshot,
   RpcButton,
};

use super::{
   games,
   matches::Team,
   medal::{
      self,
      Before,
   },
   moments::{
      self,
      Change,
   },
   plan::Plan,
};

/// The most that Discord takes for a text, and the least if there is one.
const LONGEST: usize = 128;
const SHORTEST: usize = 2;
const LONGEST_BUTTON: usize = 32;
/// Phencord doesn't send more than that, in bytes.
const MOST_BYTES: usize = 256;
const LONGEST_URL: usize = 512;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Kind {
   #[default]
   Playing,
   Listening,
   Watching,
   Competing,
}

impl Kind {
   pub(super) const ALL: [Self; 4] = [Self::Playing, Self::Listening, Self::Watching, Self::Competing];

   /// Discord's number for it. 1 would be a stream, that only works with Twitch.
   pub(super) const fn number(self) -> u8 {
      match self {
         Self::Playing => 0,
         Self::Listening => 2,
         Self::Watching => 3,
         Self::Competing => 5,
      }
   }

   pub(super) fn from_number(number: u64) -> Self {
      Self::ALL.into_iter().find(|kind| u64::from(kind.number()) == number).unwrap_or_default()
   }

   pub(super) const fn name(self) -> &'static str {
      match self {
         Self::Playing => "Playing",
         Self::Listening => "Listening",
         Self::Watching => "Watching",
         Self::Competing => "Competing",
      }
   }

   /// Together with the name of the game, like in the list of members.
   pub(super) const fn sentence(self) -> &'static str {
      match self {
         Self::Playing => "Playing {}",
         Self::Listening => "Listening to {}",
         Self::Watching => "Watching {}",
         Self::Competing => "Competing in {}",
      }
   }
}

/// The text fields of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Input {
   /// What the preset is called, others don't see it.
   Title,
   Name,
   Details,
   State,
   Large,
   LargeText,
   Small,
   SmallText,
   FirstButton,
   FirstUrl,
   SecondButton,
   SecondUrl,
   /// Not a part of an activity, it's a setting for all of them.
   AppId,
   /// Not a part of an activity, this looks for presets.
   Search,
}

impl Input {
   /// In the order of the Tab key.
   pub(super) const ALL: [Self; 14] = [
      Self::Title,
      Self::Name,
      Self::Details,
      Self::State,
      Self::Large,
      Self::LargeText,
      Self::Small,
      Self::SmallText,
      Self::FirstButton,
      Self::FirstUrl,
      Self::SecondButton,
      Self::SecondUrl,
      Self::AppId,
      Self::Search,
   ];

   pub(super) fn index(self) -> usize {
      Self::ALL.iter().position(|other| *other == self).unwrap_or(0)
   }

   /// The one that Tab goes to.
   pub(super) fn next(self, is_back: bool) -> Self {
      let count = Self::ALL.len();
      let step = if is_back { count - 1 } else { 1 };
      Self::ALL[(self.index() + step) % count]
   }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Button {
   pub(super) text: String,
   pub(super) url:  String,
}

/// The application at Discord that the game with this name has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct App {
   pub(super) id:   u64,
   pub(super) name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Activity {
   pub(super) title:        String,
   pub(super) name:         String,
   pub(super) details:      String,
   pub(super) state:        String,
   pub(super) kind:         Kind,
   /// How many people play together, and how many could.
   pub(super) party:        Option<[u32; 2]>,
   /// Whether it counts up from when it's activated.
   pub(super) has_timer:    bool,
   /// Links to pictures, or names of pictures in the application at Discord.
   pub(super) large:        String,
   pub(super) large_text:   String,
   pub(super) small:        String,
   pub(super) small_text:   String,
   pub(super) buttons:      [Button; 2],
   /// Whether both lines change by themselves.
   pub(super) change:       Change,
   /// How many matches, only if it changes like a game that has some.
   pub(super) plan:         Plan,
   /// Only there if it was copied from somebody.
   pub(super) app:          Option<App>,
   /// Only there with the tick for Medal.
   pub(super) before_medal: Option<Box<Before>>,
}

/// Something that Discord wouldn't take, and where.
pub(super) type Problem = (Input, &'static str);

impl Activity {
   /// `None` for the ones that aren't a part of it.
   pub(super) const fn text_mut(&mut self, input: Input) -> Option<&mut String> {
      let [first, second] = &mut self.buttons;
      Some(match input {
         Input::Title => &mut self.title,
         Input::Name => &mut self.name,
         Input::Details => &mut self.details,
         Input::State => &mut self.state,
         Input::Large => &mut self.large,
         Input::LargeText => &mut self.large_text,
         Input::Small => &mut self.small,
         Input::SmallText => &mut self.small_text,
         Input::FirstButton => &mut first.text,
         Input::FirstUrl => &mut first.url,
         Input::SecondButton => &mut second.text,
         Input::SecondUrl => &mut second.url,
         Input::AppId | Input::Search => return None,
      })
   }

   pub(super) fn text(&self, input: Input) -> &str {
      let [first, second] = &self.buttons;
      match input {
         Input::Title => &self.title,
         Input::Name => &self.name,
         Input::Details => &self.details,
         Input::State => &self.state,
         Input::Large => &self.large,
         Input::LargeText => &self.large_text,
         Input::Small => &self.small,
         Input::SmallText => &self.small_text,
         Input::FirstButton => &first.text,
         Input::FirstUrl => &first.url,
         Input::SecondButton => &second.text,
         Input::SecondUrl => &second.url,
         Input::AppId | Input::Search => "",
      }
   }

   /// What the preset is called, even if nobody has given it a name.
   pub(super) fn shown_title(&self) -> &str {
      if self.title.trim().is_empty() { self.name.trim() } else { self.title.trim() }
   }

   /// What is in the game that others could want to know. Only for games without an end, in the
   /// others this changes by itself.
   pub(super) fn modes(&self) -> &'static [&'static str] {
      games::named(medal::name_of_game(self)).map_or(&[], |game| game.modes)
   }

   /// Discord shows the name and the icon of this application in voice channels, so it should
   /// be the one of the game. `None` if nobody knows it.
   pub(super) fn app(&self) -> Option<String> {
      let has_names = [&self.large, &self.small].into_iter().any(|picture| !picture.trim().is_empty() && !is_link(picture.trim()));
      if has_names {
         // These pictures are only in your own application.
         return None;
      }
      let name = medal::name_of_game(self);
      let copied = self.app.as_ref().filter(|app| app.name.eq_ignore_ascii_case(name)).map(|app| app.id.to_string());
      games::named(name).and_then(|game| game.app()).map(str::to_owned).or(copied)
   }

   /// The one that Medal shows is always alone.
   pub(super) fn shown_party(&self) -> Option<[u32; 2]> {
      self.party.filter(|_| !medal::is_on(self))
   }

   /// Who can play together in this game. Medal doesn't show that.
   pub(super) fn players(&self) -> Option<Team> {
      self.play().filter(|_| !medal::is_on(self))?.1.team
   }

   /// The same, but only if it changes like a game that has matches.
   pub(super) fn team(&self) -> Option<Team> {
      self.players().filter(|_| matches!(self.change(), Change::LikeGame(_)))
   }

   /// Without what doesn't change anything.
   pub(super) fn shown_plan(&self) -> Plan {
      self.team().map_or_else(Plan::default, |team| {
         Plan {
            matches: self.plan.matches,
            people:  self.plan.people.min(team.most),
            is_off:  self.plan.is_off && self.plan.matches > 0,
         }
      })
   }

   /// Whether others would see the same.
   pub(super) fn looks_like(&self, other: &Self) -> bool {
      let without_title = |activity: &Self| {
         let mut activity = Self {
            title: String::new(),
            app: None,
            change: activity.change(),
            plan: activity.shown_plan(),
            before_medal: None,
            ..activity.clone()
         };
         for input in Input::ALL {
            if activity.is_locked(input) {
               activity.text_mut(input).map(String::clear);
            }
         }
         activity
      };
      without_title(self) == without_title(other)
   }

   pub(super) fn problems(&self) -> Vec<Problem> {
      let mut problems = Vec::new();
      if self.name.trim().is_empty() {
         problems.push((Input::Name, "It needs a name"));
      }
      for input in [Input::Name, Input::Details, Input::State, Input::LargeText, Input::SmallText] {
         let has_steps = matches!(self.change(), Change::Steps { .. }) && matches!(input, Input::Details | Input::State);
         let parts = if has_steps { moments::parts(self.text(input)) } else { vec![self.text(input)] };
         let problem = parts.into_iter().find_map(problem_of_text).filter(|_| !self.is_locked(input));
         problems.extend(problem.map(|problem| (input, problem)));
      }
      for input in [Input::Large, Input::Small] {
         problems.extend(problem_of_picture(self.text(input)).map(|problem| (input, problem)));
      }
      let inputs = [(Input::FirstButton, Input::FirstUrl), (Input::SecondButton, Input::SecondUrl)];
      for (button, (text_input, url_input)) in self.buttons.iter().zip(inputs) {
         let (text, url) = (button.text.trim(), button.url.trim());
         match (text.is_empty(), url.is_empty()) {
            (true, true) => continue,
            (true, false) => problems.push((text_input, "This button has a link, but no text")),
            (false, true) => problems.push((url_input, "This button has a text, but no link")),
            (false, false) => {},
         }
         if text.chars().count() > LONGEST_BUTTON {
            problems.push((text_input, "The text of a button can have 32 characters"));
         }
         if !url.is_empty() && !(is_link(url) && url.len() <= LONGEST_URL) {
            problems.push((url_input, "Links have to start with https://"));
         }
      }
      problems
   }

   /// What Phencord sends to Discord. `since` is in ms since 1970.
   pub(super) fn snapshot(&self, app_id: &str, since: u64) -> CustomRpcSnapshot {
      let some = |text: &str| Some(text.trim().to_owned()).filter(|text| !text.is_empty());
      let buttons = self.buttons.iter().filter_map(|button| {
         Some(RpcButton {
            label: some(&button.text)?,
            url:   some(&button.url)?,
         })
      });
      CustomRpcSnapshot {
         app_id:             app_id.to_owned(),
         app_name:           self.name.trim().to_owned(),
         activity_type:      self.kind.number(),
         details:            some(&self.details),
         state:              some(&self.state),
         large_image_key:    some(&self.large),
         large_image_text:   some(&self.large_text),
         small_image_key:    some(&self.small),
         small_image_text:   some(&self.small_text),
         start_timestamp_ms: self.has_timer.then_some(since),
         end_timestamp_ms:   None,
         buttons:            buttons.collect(),
      }
   }
}

fn problem_of_text(text: &str) -> Option<&'static str> {
   let text = text.trim();
   let length = text.chars().count();
   if length > LONGEST || text.len() > MOST_BYTES {
      Some("This is too long, 128 characters are the most")
   } else if (1..SHORTEST).contains(&length) {
      Some("This needs at least 2 characters")
   } else {
      None
   }
}

fn problem_of_picture(text: &str) -> Option<&'static str> {
   let text = text.trim();
   let is_name = text.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'));
   if text.len() > MOST_BYTES {
      Some("This link is too long, 256 characters are the most")
   } else if is_name || is_link(text) {
      None
   } else {
      Some("Links have to start with https://")
   }
}

/// Phencord and Discord only take links that everybody can open.
pub(super) fn is_link(text: &str) -> bool {
   let host = text.strip_prefix("https://").and_then(|rest| rest.split(['/', '?', '#']).next());
   host.is_some_and(|host| {
      let is_plain = host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'));
      is_plain && host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
   }) && !text.contains(char::is_whitespace)
}

/// Discord's ids are long numbers.
pub(super) fn is_app_id(text: &str) -> bool {
   (15..=21).contains(&text.len()) && text.chars().all(|c| c.is_ascii_digit())
}
