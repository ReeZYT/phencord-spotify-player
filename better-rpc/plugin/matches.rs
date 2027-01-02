//! How the games look in Discord while somebody plays them. Every script is about one match,
//! from the menu until the end of it, and starts again after that.
//!
//! Where the texts come from:
//! - PUBG: a presence that a bot has recorded, and the pictures of its application
//! - League of Legends: a player in December 2026, that was the name of the mode and the size of
//!   the party. What comes in a match is from bots that have read it before
//! - VALORANT: what a bot has seen in December 2026
//! - Rocket League: the example in Discord's documentation
//! - osu!: its own code
//!
//! The others are only similar, see `Basis`. Nobody knows whether their timer starts again with
//! a match, so it counts from when they were activated.

use super::moments::Stage;

/// How sure it is that the real game shows the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Basis {
   /// The texts are known.
   Known,
   /// The game shows something like that, but the words can be different.
   Similar,
   /// The real game only shows its name and the timer.
   OnlyName,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Play {
   pub(super) script: fn(&mut Stage),
   pub(super) basis:  Basis,
   /// Only if every script is a match with an end.
   pub(super) team:   Option<Team>,
}

/// Who can play together.
#[derive(Clone, Copy, Debug)]
pub(super) struct Team {
   pub(super) most:     u32,
   /// Whether the script always shows how many there are.
   pub(super) is_shown: bool,
}

const MINUTE: u64 = 60;

fn picture_of(app: &str, id: &str) -> String {
   format!("https://cdn.discordapp.com/app-assets/{app}/{id}.png")
}

/// After the last match somebody only sits there.
const fn before_match(stage: &Stage) -> &'static str {
   if stage.is_over() { "In Lobby" } else { "In Queue" }
}

const PUBG: &str = "530196305138417685";

pub(super) fn pubg(stage: &mut Stage) {
   const LOBBY: &str = "869098691368202300";
   const MAPS: [(&str, &str); 8] = [
      ("Erangel", "1159414173957116055"),
      ("Erangel", "1159414173957116055"),
      ("Miramar", "1136182990603554916"),
      ("Taego", "853805058045771786"),
      ("Rondo", "1177420138698522624"),
      ("Vikendi", "1046984300706398248"),
      ("Deston", "994121184931229717"),
      ("Sanhok", "1313732945718284288"),
   ];
   let (mode, size) = match stage.people() {
      Some(1) => ("solo", 1),
      Some(2) => ("duo", 2),
      Some(people) => ("squad", people),
      None => stage.usual(1, &[("solo", 1), ("duo", 2), ("squad", 4), ("squad", 4)]),
   };
   // It's in the text already.
   stage.set_party(None);
   stage.set_picture(picture_of(PUBG, LOBBY), "");
   stage.restart_timer();
   stage.show("In Lobby", mode, [45, 3 * MINUTE]);
   let (map, picture) = stage.any(&MAPS);
   stage.set_picture(picture_of(PUBG, picture), "");
   stage.restart_timer();
   // Waiting, the plane, and looking for weapons.
   stage.show(&format!("{map}, {size}/{size}"), mode, [4 * MINUTE, 9 * MINUTE]);
   let (mut alive, end) = (size, stage.now() + stage.between(14, 24) * MINUTE);
   while stage.now() < end {
      // Every fight can be the last one.
      if stage.happens(30) {
         alive -= 1;
         if alive > 0 && stage.happens(100 / u64::from(alive + 1)) {
            // You were the one, the others go on.
            stage.show(&format!("{map}, Watching, {alive}/{size}"), mode, [MINUTE, 6 * MINUTE]);
            return;
         }
      }
      if alive == 0 || stage.happens(12) {
         return;
      }
      stage.show(&format!("{map}, {alive}/{size}"), mode, [2 * MINUTE, 6 * MINUTE]);
   }
}

const LEAGUE: &str = "401518684763586560";

pub(super) fn league(stage: &mut Stage) {
   const LOGO: [&str; 2] = ["1443349464290168976", "1489021253682597959"];
   /// Everybody has some that they play the most, one row is for one role.
   const CHAMPIONS: [&[(&str, &str)]; 5] = [
      &[("Ahri", "403244852910751744"), ("Zed", "403245089037615114"), ("Yasuo", "403245083815575552"), ("Katarina", "403244943809708032")],
      &[("Jinx", "403244934511067136"), ("Caitlyn", "403244876658900992"), ("Ezreal", "403244898041462794"), ("Kai'Sa", "420288979238387712")],
      &[("Lee Sin", "403244958682841088"), ("Vi", "403245071648030720"), ("Master Yi", "403244974558281737")],
      &[("Darius", "403244885798420480"), ("Garen", "403244908502056970"), ("Sett", "735207737180553246"), ("Teemo", "403245048877023232")],
      &[("Thresh", "403245050852802561"), ("Blitzcrank", "403244871323877386"), ("Morgana", "403244982036594688"), ("Pyke", "654851254463496202")],
   ];
   /// How many seconds it takes to choose a champion, and how many minutes the match takes. In
   /// Swiftplay everybody has chosen one before the queue.
   const MODES: &[(&str, [u64; 2], [u64; 2])] = &[
      ("ARAM: Mayhem", [70, 110], [13, 24]),
      ("ARAM: Mayhem", [70, 110], [13, 24]),
      ("Swiftplay", [0, 0], [13, 27]),
      ("Ranked Flex", [4 * MINUTE, 6 * MINUTE], [19, 41]),
   ];
   let people = stage.people().unwrap_or_else(|| stage.usual(3, &[1, 1, 2, 3, 5]));
   // Four people can't play Ranked Flex together.
   let (mode, [least, most], time) = stage.usual(2, if people == 4 { &MODES[..3] } else { MODES });
   stage.set_party(Some([people, 5]));
   stage.set_picture(picture_of(LOGO[0], LOGO[1]), "");
   stage.show_whole_time();
   stage.show(mode, "", [30, 3 * MINUTE]);
   loop {
      stage.show_whole_time();
      stage.show(mode, "In Queue", [MINUTE, 5 * MINUTE]);
      if most == 0 {
         break;
      }
      stage.restart_timer();
      // Sometimes somebody leaves, and everybody has to wait again.
      if !stage.happens(12) {
         stage.show(mode, "In Champion Select", [least, most]);
         break;
      }
      stage.show(mode, "In Champion Select", [30, least]);
   }
   let role = stage.usual(1, &CHAMPIONS);
   let (champion, picture) = stage.any(role);
   stage.set_picture(picture_of(LEAGUE, picture), champion);
   stage.restart_timer();
   stage.show(mode, "In Game", time.map(|minutes| minutes * MINUTE));
}

pub(super) fn tactics(stage: &mut Stage) {
   let mode = "Teamfight Tactics (Ranked)";
   stage.set_picture(picture_of(LEAGUE, TACTICS_LOGO), "");
   for (state, time) in [("In Lobby", [20, 2 * MINUTE]), ("In Queue", [20, 2 * MINUTE]), ("In Game", [22 * MINUTE, 38 * MINUTE])] {
      stage.restart_timer();
      stage.show(mode, state, time);
   }
}

const TACTICS_LOGO: &str = concat!("653758", "171525", "021696");

/// The score of a match, until `is_done` says that it's over. That gets the better and the worse
/// side.
fn rounds(stage: &mut Stage, is_done: fn(u64, u64) -> bool, time: [u64; 2], line: &dyn Fn(u64, u64) -> [String; 2]) {
   let (mut ours, mut theirs) = (0, 0);
   let strength = stage.between(38, 62);
   loop {
      let [details, state] = line(ours, theirs);
      stage.show(&details, &state, time);
      if stage.happens(strength) {
         ours += 1;
      } else {
         theirs += 1;
      }
      if is_done(ours.max(theirs), ours.min(theirs)) {
         return;
      }
   }
}

pub(super) fn valorant(stage: &mut Stage) {
   // Only how many are in the party.
   let people = stage.people().unwrap_or_else(|| stage.usual(1, &[1, 2, 2, 3, 5]));
   stage.set_party(Some([people, 5]));
   // The same for Competitive.
   let mode = if people == 4 { "Unrated" } else { "Competitive" };
   stage.restart_timer();
   stage.show("", "", [3 * MINUTE, 8 * MINUTE]);
   let map = stage.any(&["Ascent", "Bind", "Haven", "Lotus", "Split", "Sunset", "Abyss", "Corrode"]);
   stage.restart_timer();
   // Only Competitive goes on until somebody is two rounds ahead.
   let is_done = if people == 4 { |most, _| most == 13 } else { |most, least| most >= 13 && most - least >= 2 };
   rounds(stage, is_done, [75, 130], &|ours, theirs| [format!("{mode} ({map}) {ours} - {theirs}"), String::new()]);
}

pub(super) fn rocket_league(stage: &mut Stage) {
   let modes = ["Ranked Duos", "Ranked Duos", "Ranked Standard"];
   let mode = if stage.people() == Some(3) { modes[2] } else { stage.usual(1, &modes) };
   stage.restart_timer();
   stage.show("", "", [40, 3 * MINUTE]);
   stage.restart_timer();
   // Five minutes, and the time after every goal.
   let end = stage.between(330, 480);
   let (mut ours, mut theirs, mut now) = (0, 0, 0);
   while now < end {
      let time = stage.between(25, 110);
      stage.show(&format!("{mode}: {ours}-{theirs}"), "In a Match", [time, time]);
      now += time;
      if stage.happens(50) {
         ours += 1;
      } else {
         theirs += 1;
      }
   }
}

pub(super) fn osu(stage: &mut Stage) {
   const MAPS: [&str; 8] = [
      "xi - FREEDOM DiVE [FOUR DIMENSIONS]",
      "xi - Blue Zenith [FOUR DIMENSIONS]",
      "DragonForce - Through the Fire and Flames [Legend]",
      "Kenji Ninuma - DISCO PRINCE [Normal]",
      "Camellia - Exit This Earth's Atomosphere [Evolution]",
      "Nekomata Master - Far east nightbird [Extra]",
      "Panda Eyes & Teminite - Highscore [Game Over]",
      "UNDEAD CORPORATION - Everything will freeze [Time Freeze]",
   ];
   stage.set_picture(picture_of("367827983903490050", "1201942858899136512"), "");
   for _ in 0..3 {
      stage.show("", "Choosing a beatmap", [20, 100]);
      let map = stage.any(&MAPS);
      // Nobody gets through the hard ones with the first try.
      for _ in 0..stage.between(1, 3) {
         stage.show(map, "Clicking circles", [60, 4 * MINUTE]);
      }
   }
}

/// Less and less are left, until you are out. The whole match takes this many minutes.
fn remaining(stage: &mut Stage, details: &str, all: u64, [least, most]: [u64; 2], unit: &str) {
   let whole = stage.between(least * MINUTE, most * MINUTE);
   // Most of the time others are better.
   let end = if stage.happens(15) { whole } else { stage.between(3 * MINUTE, whole) };
   let (mut left, mut now) = (all, 0);
   while left > 1 && now < end {
      let time = stage.between(50, 120);
      stage.show(details, &format!("In Match - {left} {unit}"), [time, time]);
      now += time;
      // Many are out at the beginning.
      let share = 100 - (now * 100 / whole).min(100);
      left = (all * share * share / 10_000 + stage.between(0, 2)).clamp(1, left - 1);
   }
}

pub(super) fn fortnite(stage: &mut Stage) {
   let mode = stage.usual(1, &["Battle Royale", "Battle Royale", "Zero Build"]);
   stage.show(mode, "In Lobby", [MINUTE, 4 * MINUTE]);
   remaining(stage, mode, 100, [18, 24], "Remaining");
}

pub(super) fn apex(stage: &mut Stage) {
   let map = stage.any(&["Kings Canyon", "World's Edge", "Olympus", "Storm Point", "Broken Moon", "E-District"]);
   stage.show("Ranked Leagues", "In Lobby", [MINUTE, 4 * MINUTE]);
   remaining(stage, &format!("Ranked Leagues - {map}"), 20, [16, 22], "Squads Left");
}

pub(super) fn warzone(stage: &mut Stage) {
   stage.show("Warzone", "In Lobby", [MINUTE, 5 * MINUTE]);
   // The small maps have less people and are over sooner.
   let (map, all, time) = stage.any(&[("Verdansk", 150, [21, 27]), ("Verdansk", 150, [21, 27]), ("Rebirth Island", 48, [12, 16]), ("Haven's Hollow", 48, [12, 16])]);
   remaining(stage, &format!("Warzone - {map}"), all, time, "Alive");
}

pub(super) fn counter_strike(stage: &mut Stage) {
   let state = before_match(stage);
   stage.show("Premier", state, [MINUTE, 5 * MINUTE]);
   let map = stage.any(&["Mirage", "Inferno", "Dust II", "Nuke", "Ancient", "Overpass", "Train"]);
   // After 12 : 12 they play six more rounds, and then again if nobody has won four of them.
   let is_done = |most, least| if least < 12 { most == 13 } else { most == 16 + (least - 12) / 3 * 3 };
   rounds(stage, is_done, [70, 125], &|ours, theirs| [format!("Premier - {map}"), format!("{ours} : {theirs}")]);
}

pub(super) fn siege(stage: &mut Stage) {
   stage.show("In Menu", "", [MINUTE, 5 * MINUTE]);
   let map = stage.any(&["Oregon", "Clubhouse", "Bank", "Border", "Chalet", "Kafe Dostoyevsky", "Consulate", "Villa"]);
   // The fifth one always decides.
   rounds(stage, |most, least| most == 5 || most == 4 && least < 3, [3 * MINUTE, 5 * MINUTE], &|ours, theirs| [format!("Ranked - {map}"), format!("{ours} - {theirs}")]);
}

pub(super) fn overwatch(stage: &mut Stage) {
   let state = before_match(stage);
   stage.show("Competitive", state, [2 * MINUTE, 6 * MINUTE]);
   let map = stage.any(&["King's Row", "Ilios", "Lijiang Tower", "Dorado", "Hollywood", "Numbani", "Busan", "Rialto"]);
   stage.show("Competitive", map, [9 * MINUTE, 19 * MINUTE]);
}

pub(super) fn rivals(stage: &mut Stage) {
   let state = before_match(stage);
   stage.show("Competitive", state, [MINUTE, 3 * MINUTE]);
   let map = stage.any(&["Tokyo 2099", "Yggsgard", "Klyntar", "Intergalactic Empire of Wakanda", "Hydra Charteris Base"]);
   stage.show("Competitive", map, [10 * MINUTE, 21 * MINUTE]);
}

pub(super) fn vrchat(stage: &mut Stage) {
   let status = stage.usual(1, &["Online", "Join Me", "Ask Me"]);
   if stage.is_over() || stage.happens(35) {
         stage.set_party(None);
      stage.show(status, "In a Private World", [12 * MINUTE, 45 * MINUTE]);
      return;
   }
   // People come and go.
   let most = stage.any(&[16, 24, 32, 40]);
   let mut people = stage.between(5, most - 2);
   for _ in 0..stage.between(4, 12) {
      stage.set_party(Some([people as u32, most as u32]));
      stage.show(status, "In a Public World", [2 * MINUTE, 6 * MINUTE]);
      people = if stage.happens(50) { people + stage.between(1, 3) } else { people.saturating_sub(stage.between(1, 3)) };
      people = people.clamp(2, most);
   }
}
