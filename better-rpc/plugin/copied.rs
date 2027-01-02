//! Makes a preset of what somebody else plays. Discord's servers tell everybody's activities
//! like this, see `people`.

use serde_json::Value;

use super::{
   activity::{
      Activity,
      App,
      Kind,
      is_link,
   },
   games,
   matches::Basis,
   moments::Change,
};

/// The most that `Activity::problems` takes for a link.
const LONGEST_LINK: usize = 256;
const CUSTOM_STATUS: u64 = 4;
/// For example that somebody is in a voice channel.
const HANG_STATUS: u64 = 6;

/// What somebody does, and the application of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Copied {
   pub(super) activity: Activity,
   pub(super) app_id:   Option<u64>,
   /// In ms since 1970.
   pub(super) started:  Option<u64>,
}

/// `None` for a status and what nobody can show again. The links of buttons are only known
/// to the one who plays, so they're left out.
pub(super) fn from_json(json: &Value) -> Option<Copied> {
   let kind = json["type"].as_u64()?;
   let name = text(&json["name"]);
   if matches!(kind, CUSTOM_STATUS | HANG_STATUS) || name.is_empty() {
      return None;
   }
   let app_id = number(&json["application_id"]);
   let assets = &json["assets"];
   let large = picture(&assets["large_image"], app_id);
   let game = games::named(&name);
   let started = number(&json["timestamps"]["start"]);
   let activity = Activity {
      title: game.map_or(&*name, |game| game.title).to_owned(),
      details: text(&json["details"]),
      state: text(&json["state"]),
      party: party(&json["party"]["size"]),
      kind: Kind::from_number(kind),
      has_timer: started.is_some(),
      large: large.or_else(|| game.map(|game| game.picture())).unwrap_or_default(),
      large_text: text(&assets["large_text"]),
      small: picture(&assets["small_image"], app_id).unwrap_or_default(),
      small_text: text(&assets["small_text"]),
      app: app_id.map(|id| App { id, name: name.clone() }),
      name,
      ..Activity::default()
   };
   let mut activity = activity;
   if let Some((title, play)) = activity.play().filter(|(_, play)| play.team.is_some() && play.basis != Basis::OnlyName) {
      // Nobody is in the same round forever. What was there comes back without that.
      let people = activity.party.map_or(0, |[people, _]| people);
      activity.plan.people = play.team.map_or(0, |team| people.min(team.most));
      activity.change = Change::LikeGame(title);
   }
   Some(Copied { activity, app_id, started })
}

fn text(json: &Value) -> String {
   json.as_str().unwrap_or_default().trim().to_owned()
}

/// Ids are texts in Discord's JSON, but not always.
pub(super) fn number(json: &Value) -> Option<u64> {
   json.as_u64().or_else(|| json.as_str()?.parse().ok())
}

/// Nobody can play alone with 0 people.
pub(super) fn party(json: &Value) -> Option<[u32; 2]> {
   let size = [number(&json[0])?, number(&json[1])?].map(|size| u32::try_from(size).unwrap_or(0));
   Some(size).filter(|[size, most]| *size > 0 && size <= most)
}

/// A link that everybody can open, for one of Discord's own names of pictures.
fn picture(json: &Value, app_id: Option<u64>) -> Option<String> {
   let name = json.as_str()?;
   let link = if let Some(path) = name.strip_prefix("mp:") {
      let link = format!("https://media.discordapp.net/{path}");
      if link.len() > LONGEST_LINK { original(path)? } else { link }
   } else if let Some(id) = name.strip_prefix("spotify:") {
      format!("https://i.scdn.co/image/{id}")
   } else if name.chars().all(|c| c.is_ascii_digit()) {
      format!("https://cdn.discordapp.com/app-assets/{}/{name}.png", app_id?)
   } else {
      name.to_owned()
   };
   (link.len() <= LONGEST_LINK && is_link(&link)).then_some(link)
}

/// Discord's copies of other pictures have their link in them: `external/<hash>/https/<link>`.
fn original(path: &str) -> Option<String> {
   let (_, link) = path.strip_prefix("external/")?.split_once("/https/")?;
   Some(format!("https://{link}"))
}
