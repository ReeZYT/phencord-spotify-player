//! The presets that are always there, the same as Discord shows them for the real game. Most
//! games only show their name, their icon and the timer there, so these have no texts either.
//! `matches` has the others.
//!
//! The names and the pictures come from Discord's own list of games. All of them were looked
//! at.

use super::{
   activity::Activity,
   matches::{
      self,
      Basis::{
         Known,
         OnlyName,
         Similar,
      },
      Play,
   },
   moments::{
      Change,
      Stage,
   },
};

#[derive(Debug)]
pub(super) struct Game {
   pub(super) title: &'static str,
   /// What others see, if that's something else.
   pub(super) name:  &'static str,
   /// The application of the game at Discord, and its icon there.
   picture:          &'static str,
   /// Only if there is something that changes.
   pub(super) play:  Option<Play>,
   /// What somebody can choose, if the game is about that and not about matches.
   pub(super) modes: &'static [&'static str],
}

const fn game(title: &'static str, picture: &'static str) -> Game {
   Game {
      title,
      name: title,
      picture,
      play: None,
      modes: &[],
   }
}

impl Game {
   const fn named(mut self, name: &'static str) -> Self {
      self.name = name;
      self
   }

   const fn plays(mut self, script: fn(&mut Stage), basis: matches::Basis) -> Self {
      self.play = Some(Play {
         script,
         basis,
         team: None,
      });
      self
   }

   /// It's played in matches, with up to `most` people together.
   const fn with_team(mut self, most: u32, is_shown: bool) -> Self {
      if let Some(play) = &mut self.play {
         play.team = Some(matches::Team { most, is_shown });
      }
      self
   }

   const fn with_modes(mut self, modes: &'static [&'static str]) -> Self {
      self.modes = modes;
      self
   }

   pub(super) fn activity(&self) -> Activity {
      let changes = self.play.is_some_and(|play| play.basis != OnlyName);
      Activity {
         title: self.title.to_owned(),
         name: self.name.to_owned(),
         has_timer: true,
         large: self.picture(),
         change: if changes { Change::LikeGame(self.title) } else { Change::Never },
         ..Activity::default()
      }
   }

   pub(super) fn picture(&self) -> String {
      format!("https://cdn.discordapp.com/app-icons/{}.png?size=256", self.picture)
   }

   pub(super) fn app(&self) -> Option<&'static str> {
      self.picture.split_once('/').map(|(app, _)| app)
   }
}

/// Some of the most popular ones.
const ROBLOX: &[&str] = &[
   "Brookhaven RP",
   "Blox Fruits",
   "Grow a Garden",
   "Steal a Brainrot",
   "99 Nights in the Forest",
   "Adopt Me!",
   "Blade Ball",
   "Murder Mystery 2",
   "Dress To Impress",
   "RIVALS",
];
const MINECRAFT: &[&str] = &["Singleplayer", "Multiplayer", "Survival", "Creative", "Hardcore", "Bed Wars", "SkyBlock"];
/// For the corner, see `medal`. It's from Apple's App Store.
pub(super) const MEDAL: &str =
   "https://is1-ssl.mzstatic.com/image/thumb/Purple211/v4/60/c7/af/60c7aff9-93de-8346-9e9c-85e26e41b859/MedalIcon-0-0-1x_U007emarketing-0-8-0-sRGB-85-220.png/512x512bb.jpg";

/// The one that this preset is about, if it's one of them.
pub(super) fn find(title: &str) -> Option<&'static Game> {
   GAMES.iter().find(|game| game.title == title)
}

/// The same, but from what others see.
pub(super) fn named(name: &str) -> Option<&'static Game> {
   let name = name.trim();
   GAMES.iter().find(|game| game.name.eq_ignore_ascii_case(name) || game.title.eq_ignore_ascii_case(name))
}

/// The most popular ones first, and then from A to Z.
#[rustfmt::skip]
pub(super) const GAMES: &[Game] = &[
   game("Roblox", "363445589247131668/f2b60e350a2097289b3b0b877495e55f").named("ROBLOX").with_modes(ROBLOX),
   game("Counter-Strike 2", "1158877933042143272/558f5a26ecb3b17c3dea3d15c1df537a").plays(matches::counter_strike, OnlyName).with_team(5, false),
   game("League of Legends", "1402418696126992445/7c99428541032ac02ec6981d88b78fb7").plays(matches::league, Similar).with_team(5, true),
   game("Minecraft", "1402418491272986635/166fbad351ecdd02d11a3b464748f66b").with_modes(MINECRAFT),
   game("Fortnite", "1402418703554842694/c1864b38910c209afd5bf6423b672022").plays(matches::fortnite, Similar).with_team(4, false),
   game("VALORANT", "700136079562375258/11f81959f4fdd76ca6c39c59eac256c1").plays(matches::valorant, Known).with_team(5, true),
   game("Grand Theft Auto V", "1421192030440263791/419a062fd532ffb5abff6ea227d7c003").named("Grand Theft Auto V Enhanced"),
   game("Rocket League", "356877880938070016/a74899a5190c48a3e6ce9f8d2eaff348").plays(matches::rocket_league, Known).with_team(3, false),
   game("Call of Duty", "1539812812854132867/532b24566a2cdde9646052b7e4d43bc0").plays(matches::warzone, OnlyName).with_team(4, false),
   game("Call of Duty: MW4", "1554868854029811803/84f274b530d0eca2a8806a7c99e5956e").named("Call of Duty®: Modern Warfare 4"),
   game("EA Sports FC 26", "1421154726023532544/e9cd3aff85473f6d4e19ba9bf1b443f7"),
   game("Overwatch", "356875221078245376/a60bb76ba4d4acafbd4cb9aad6e61739").plays(matches::overwatch, OnlyName).with_team(5, false),
   game("Apex Legends", "542075586886107149/91fac0600c5b6527c1aea95a93c6a8e0").plays(matches::apex, Similar).with_team(3, false),
   game("Rainbow Six Siege", "356876590342340608/01125e693db476e6f83f7d9769080fd0").plays(matches::siege, Similar).with_team(5, false),
   game("Battlefield 6", "1425690433018925056/385864ebfdda22c76c0bd944c8722efd"),
   game("Marvel Rivals", "1314395942253756416/2dd7882b887306ab5afad03452869ad8").plays(matches::rivals, Similar).with_team(6, false),
   game("ARC Raiders", "1432419613165228174/7ce8aa26a0dd472740eebeb9c25e6577"),
   game("Among Us", "1402418440685486130/e6cf30ebdaf6e657f636f391b29f06f8"),
   game("BeamNG.drive", "363413743335374859/7cdf03d0914abf557c372f81182b4039"),
   game("Clash Royale", "1420796862369239162/f05da0166e18fb43448c33dfac7a6f8b"),
   game("Cyberpunk 2077", "787443973538971748/023b9ec72cd60e31e25bca878c77984a"),
   game("Dead by Daylight", "357607133254254632/10e00dd3d2a7677eed99edb506d21c15"),
   game("Deadlock", "1276737795012165766/08e679bae42c738a66c1b2e0e546ecc0"),
   game("Destiny 2", "372438022647578634/876323877dd2f3e3fdfc1637a30eb356"),
   game("Dota 2", "356875988589740042/6b4b3fa4c83555d3008de69d33a60588"),
   game("ELDEN RING", "1402418436809953330/28c674e1de18e7a100a44559d64a55b8"),
   game("Escape from Tarkov", "406637848297472017/5157d17951501b45c4bbca41571a19fe"),
   game("Euro Truck Simulator 2", "1402418075726254102/46bfdfc58e4eacbfde29b2461e118e78"),
   game("Genshin Impact", "762434991303950386/0a7cc00267310bf4afdd78b175a7aeea"),
   game("Geometry Dash", "356942674672091136/67f35d9429ee338d6f2824163c1b773d"),
   game("Hearthstone", "356875890958925834/584d496943e719a759906563442d2a87"),
   game("Hollow Knight: Silksong", "1413176957381771337/be0d6b8a18a1e177dafc5d8b0e8fde7e"),
   game("Honkai: Star Rail", "1121201675240210523/444d067889922e42b0af99b13e5d5c72"),
   game("Lethal Company", "1167674267748540516/4f1ee29121b9a0f4dfcc4ce6bb9bd5af"),
   game("osu!", "1402418239342120960/ea86f6c52576847a7cb81f1c1faa18a3").plays(matches::osu, Known),
   game("Palworld", "1197827812623650866/f2039761488809de552d44ebc6739ffe"),
   game("PUBG", "1402418717781921935/9d616d0c960ff87c3bc6beb9475362f5").named("PUBG: BATTLEGROUNDS").plays(matches::pubg, Known).with_team(4, true),
   game("R.E.P.O.", "1344368447928401961/7ca82489f26e61746f10274de3929e47"),
   game("Red Dead Redemption 2", "1402418648332898466/86479a5f873535f5b432c738a0bb400c"),
   game("Rust", "1402418594532298837/9ab7e18473429b016307b867e6c924a4"),
   game("Sea of Thieves", "1402418082366095493/1a71e40399e3d8b311b9455dd8ca28d9"),
   game("Stardew Valley", "359509387670192128/1e84012079d438b46bbb3c3bf2a409bb"),
   game("Teamfight Tactics", "1549082450502623313/da1e6670ec826300ad3dc50157a6ba16").plays(matches::tactics, OnlyName).with_team(3, false),
   game("Terraria", "1402418344912752671/4c3c185abc0dfb4cb1ec5612de4d7366"),
   game("THE FINALS", "1182713227491147776/b5e88216b2c5f93553c2d53bd859aff9"),
   game("The Sims 4", "359509007423242240/06273f5ee526b4ee9bd35ec60d707582"),
   game("VRChat", "398632010442211348/5881acfa9405ee69158591ec1a791c74").plays(matches::vrchat, Similar),
   game("War Thunder", "357607478105604096/b23dfa191e3f3aa8142572110a99723f"),
   game("Wuthering Waves", "1247227126416146462/1e7d7e9ca69ea0951467994c581f70f5"),
];
