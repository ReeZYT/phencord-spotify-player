//! Your own presets, and what is live. Phencord saves it for us.

use serde_json::{
   Value,
   json,
};

use super::{
   activity::{
      Activity,
      App,
      Button,
      Kind,
   },
   copied,
   desk::{
      Live,
      Own,
      Source,
   },
   games,
   medal::Before,
   moments::{
      Change,
      Pace,
      Start,
   },
   plan::Plan,
};

pub(super) fn to_json(own: &[Own], live: Option<&Live>) -> Value {
   let own: Vec<_> = own.iter().map(|own| {
      let mut json = activity_to_json(&own.activity);
      json["id"] = own.id.into();
      json
   }).collect();
   let live = live.map(|live| {
      let mut json = activity_to_json(&live.activity);
      match live.source {
         Source::Own(id) => json["id"] = id.into(),
         // The position can be another one after an update.
         Source::Game(index) => json["game"] = games::GAMES.get(index).map(|game| game.title).into(),
         Source::New => {},
      }
      if live.plan().matches > 0 {
         // It goes on with the same match.
         json["progress"] = json!({ "since": live.start.since, "began": live.start.began, "luck": live.start.luck, "last": live.last });
      }
      json
   });
   json!({ "presets": own, "live": live })
}

/// What is broken is left out.
pub(super) fn from_json(json: &Value, now: u64) -> (Vec<Own>, Option<Live>) {
   let mut own: Vec<Own> = Vec::new();
   for preset in json["presets"].as_array().into_iter().flatten().filter(|preset| preset.is_object()) {
      let id = preset["id"].as_u64().filter(|id| own.iter().all(|other| other.id != *id));
      own.push(Own {
         id:       id.unwrap_or_else(|| next_id(&own)),
         activity: activity_from_json(preset),
      });
   }
   let live = Some(&json["live"]).filter(|live| live.is_object()).map(|live| {
      let game = live["game"].as_str().and_then(|title| games::GAMES.iter().position(|game| game.title == title));
      let source = match (live["id"].as_u64(), game) {
         (Some(id), _) => Source::Own(id),
         (None, Some(index)) => Source::Game(index),
         (None, None) => Source::New,
      };
      let progress = &live["progress"];
      Live {
         activity: activity_from_json(live),
         source,
         start: Start {
            since: progress["since"].as_u64().unwrap_or(now),
            began: progress["began"].as_u64().unwrap_or(now),
            luck:  progress["luck"].as_u64().unwrap_or(now),
         },
         last: progress["last"].as_u64().and_then(|last| u32::try_from(last).ok()),
      }
   });
   (own, live)
}

pub(super) fn next_id(own: &[Own]) -> u64 {
   own.iter().map(|own| own.id).max().unwrap_or(0) + 1
}

fn activity_to_json(activity: &Activity) -> Value {
   let before = activity.before_medal.as_ref().map(|before| {
      json!({
         "name": before.name,
         "details": before.details,
         "state": before.state,
         "small": before.small,
         "smallText": before.small_text,
         "buttons": buttons_to_json(&before.buttons),
      })
   });
   json!({
      "title": activity.title,
      "name": activity.name,
      "details": activity.details,
      "state": activity.state,
      "type": activity.kind.number(),
      "party": activity.party,
      "timer": activity.has_timer,
      "large": activity.large,
      "largeText": activity.large_text,
      "small": activity.small,
      "smallText": activity.small_text,
      "buttons": buttons_to_json(&activity.buttons),
      "change": change_to_json(activity.change),
      "plan": activity.plan.to_json(),
      "app": activity.app.as_ref().map(|app| json!({ "id": app.id, "name": app.name })),
      "beforeMedal": before,
   })
}

fn change_to_json(change: Change) -> Value {
   match change {
      Change::Never => Value::Null,
      Change::LikeGame(title) => json!({ "game": title }),
      Change::Steps { is_random, pace } => json!({ "random": is_random, "pace": pace.number() }),
   }
}

fn change_from_json(json: &Value) -> Change {
   if let Some(game) = json["game"].as_str().and_then(games::find).filter(|game| game.play.is_some()) {
      return Change::LikeGame(game.title);
   }
   let pace = json["pace"].as_u64().and_then(|number| Pace::ALL.get(number as usize));
   pace.map_or(Change::Never, |pace| {
      Change::Steps {
         is_random: json["random"] == true,
         pace:      *pace,
      }
   })
}

fn buttons_to_json(buttons: &[Button; 2]) -> Value {
   buttons.iter().map(|button| json!({ "text": button.text, "url": button.url })).collect()
}

fn buttons_from_json(json: &Value) -> [Button; 2] {
   [0, 1].map(|index| {
      Button {
         text: text(&json[index]["text"]),
         url:  text(&json[index]["url"]),
      }
   })
}

fn text(json: &Value) -> String {
   json.as_str().unwrap_or_default().to_owned()
}

fn activity_from_json(json: &Value) -> Activity {
   let before = Some(&json["beforeMedal"]).filter(|before| before.is_object()).map(|before| {
      Box::new(Before {
         name:       text(&before["name"]),
         details:    text(&before["details"]),
         state:      text(&before["state"]),
         small:      text(&before["small"]),
         small_text: text(&before["smallText"]),
         buttons:    buttons_from_json(&before["buttons"]),
      })
   });
   Activity {
      title:        text(&json["title"]),
      name:         text(&json["name"]),
      details:      text(&json["details"]),
      state:        text(&json["state"]),
      kind:         Kind::from_number(json["type"].as_u64().unwrap_or(0)),
      party:        copied::party(&json["party"]),
      has_timer:    json["timer"] != false,
      large:        text(&json["large"]),
      large_text:   text(&json["largeText"]),
      small:        text(&json["small"]),
      small_text:   text(&json["smallText"]),
      buttons:      buttons_from_json(&json["buttons"]),
      change:       change_from_json(&json["change"]),
      plan:         Plan::from_json(&json["plan"]),
      app:          json["app"]["id"].as_u64().map(|id| App { id, name: text(&json["app"]["name"]) }),
      before_medal: before,
   }
}
