//! Where the music comes out and how it sounds. What only Spotify's own apps can
//! do is there too, with the reason.

use phencord_themes::{
   ElementStyle,
   FlexDir,
};

use super::super::{
   super::{
      super::{
         language::say,
         scroll,
         state::{
            Repeat,
            Song,
         },
      },
      style::{
         FULL,
         boxed,
         edges,
         panel,
         px,
      },
      tokens::Font,
   },
   Scene,
   pieces::{
      heading,
      words,
   },
   scroller::{
      Row,
      scroller,
   },
   states::paragraph,
};
use crate::plugins::api::{
   Ui,
   UiColor,
};

const HEADING: f32 = 40.0;
const FACT: f32 = 48.0;
const MISSING: f32 = 76.0;

/// Things that somebody could look for here.
const NOT_POSSIBLE: [(&str, &str); 4] = [
   ("Canvas and videos", "Spotify only shows them in its own apps"),
   ("Crossfade and Automix", "Turn them on in the Spotify app. Other apps can't change them"),
   ("Equalizer", "Spotify plays the sound itself, so nobody else can change it"),
   ("Play in a voice channel", "Only you can hear it. Spotify doesn't allow playing it for others"),
];

pub(super) fn info(scene: &Scene<'_>) -> Ui {
   let width = scene.room.side;
   let mut rows = vec![Row::new(HEADING, move |_| heading("Right now", width - 16.0))];
   rows.extend(facts(scene).into_iter().map(|(name, value)| {
      Row::new(FACT, move |_| {
         let value = words(say(&value), Font::TITLE, width - 40.0, UiColor::Strong);
         both(name, UiColor::Muted, value)
      })
   }));
   rows.push(Row::new(HEADING, move |_| heading("Not possible here", width - 16.0)));
   rows.extend(NOT_POSSIBLE.map(|(name, why)| {
      Row::new(MISSING, move |_| {
         both(name, UiColor::Muted, paragraph(why, Font::TINY, width - 40.0, UiColor::Muted))
      })
   }));
   scroller(scene, scroll::SIDE, width, "phencord-player-info", &rows)
}

/// How good the sound of the song is, for example `Lossless, 24 bit`.
pub(in super::super) fn quality(song: Option<&Song>) -> String {
   let Some(quality) = song.and_then(|song| song.quality.as_deref()) else {
      return say("Only known while Discord plays").to_owned();
   };
   let (tier, bits) = quality.split_at(quality.find(',').unwrap_or(quality.len()));
   format!("{}{bits}", say(tier))
}

fn facts(scene: &Scene<'_>) -> Vec<(&'static str, String)> {
   let Some(song) = scene.now.map(|now| now.song()).filter(|song| !song.is_idle) else {
      return vec![("Plays on", "Nothing is playing".to_owned())];
   };
   let mut facts = Vec::new();
   let device = song.device.clone().unwrap_or_else(|| "Another device".to_owned());
   facts.push(("Plays on", device));
   facts.push(("Quality", quality(Some(song))));
   if let Some(volume) = song.volume {
      facts.push(("Volume", format!("{volume}%")));
   }
   if let Some(is_on) = song.shuffle {
      let text = match (is_on, song.is_smart) {
         (false, _) => "Off",
         (true, false) => "On",
         (true, true) => "On, with suggestions",
      };
      facts.push(("Shuffle", text.to_owned()));
   }
   if let Some(repeat) = song.repeat {
      let text = match repeat {
         Repeat::Off => "Off",
         Repeat::All => "Everything",
         Repeat::One => "This song",
      };
      facts.push(("Repeat", text.to_owned()));
   }
   facts
}

fn both(name: &str, color: UiColor, value: Ui) -> Ui {
   let look = ElementStyle {
      flex_direction: Some(FlexDir::Column),
      row_gap: px(2.0),
      width: FULL,
      padding: edges(4.0, 8.0, 0.0, 8.0),
      ..ElementStyle::default()
   };
   boxed(panel(look, vec![words(say(name), Font::SMALL, 280.0, color), value]))
}

#[cfg(test)]
mod tests {
   use super::*;
   use super::super::super::super::super::{
      language::{
         Language,
         set,
      },
      tests::lock,
   };

   #[test]
   fn says_how_good_the_sound_is() {
      let _lock = lock();
      set(Language::German);
      let said = ["Low", "Normal", "High", "Very high", "Lossless", "Lossless, 24 bit", "Something new"].map(|text| {
         let song = Song {
            quality: Some(text.to_owned()),
            ..Song::default()
         };
         quality(Some(&song))
      });
      set(Language::English);
      let german = ["Niedrig", "Normal", "Hoch", "Sehr hoch", "Verlustfrei", "Verlustfrei, 24 bit", "Something new"];
      assert_eq!(said, german);
      assert_eq!(quality(None), "Only known while Discord plays");
   }
}
