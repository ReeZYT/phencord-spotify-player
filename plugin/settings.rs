//! What can be changed in Phencord's own settings. Everything else is on the
//! profile page of the big player, see `preferences`.

use super::super::api::{
   HookCaps,
   PluginSpec,
   SettingDef,
   SettingKind,
};

// Keys in Phencord's config.
pub(super) const SHOW_ALBUM: &str = "showAlbum";
pub(super) const HIDE_WHEN_PAUSED: &str = "hideWhenPaused";
pub(super) const OTHER_DEVICES: &str = "otherDevices";
pub(super) const LYRICS: &str = "lyrics";
pub(super) const VOLUME: &str = "volume";
pub(super) const LYRICS_ROWS: &str = "lyricsRows";
pub(super) const PLAY_HERE: &str = "playHere";
pub(super) const SOLOIST_KEY: &str = "soloistKey";
pub(super) const CLIENT_ID: &str = "spotifyClientId";

pub const SPEC: PluginSpec = PluginSpec {
   id:               "spotifyPlayer",
   name:             "SpotifyPlayer",
   description:      "Shows the current Spotify song above your name, with cover, progress bar and buttons",
   authors:          &["ReeZ"],
   tags:             &["Media", "Activity"],
   required:         false,
   hidden:           false,
   requires_restart: false,
   default_enabled:  false,
   dependencies:     &[],
   capabilities:     HookCaps(HookCaps::UI.0 | HookCaps::LOCAL_STORE.0 | HookCaps::GATEWAY.0),
   settings:         &[
      SettingDef {
         key:              OTHER_DEVICES,
         label:            "Other devices",
         description:      "Also show what plays on your phone and so on. Uses the Spotify account that is linked to Discord",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              VOLUME,
         label:            "Volume slider",
         description:      "Changes the volume in Spotify, not the one in Windows. Needs Spotify Premium and the setting \"Other devices\"",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              PLAY_HERE,
         label:            "Play without the Spotify app",
         description:      "Discord becomes a Spotify device of its own. Downloads Spotify's player Soloist, needs Spotify Premium and a key",
         kind:             SettingKind::Bool { default: false },
         requires_restart: false,
      },
      SettingDef {
         key:              SOLOIST_KEY,
         label:            "Soloist key",
         description:      "Create it at developer.spotify.com/dashboard/soloist. Click into the field and paste it with Ctrl+V. It's like a password, so don't share it",
         kind:             SettingKind::String {
            default:     "",
            placeholder: "Paste your key here",
         },
         requires_restart: false,
      },
      SettingDef {
         key:              CLIENT_ID,
         label:            "Spotify client ID",
         description:      "Only needed to add songs to your playlists and to remove them. The README explains how to get one",
         kind:             SettingKind::String {
            default:     "",
            placeholder: "Paste your client ID here",
         },
         requires_restart: false,
      },
      SettingDef {
         key:              LYRICS,
         label:            "Lyrics",
         description:      "Shows the line that is sung right now. Sends title, artist, album and length of the song to lrclib.net",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              LYRICS_ROWS,
         label:            "Lines of lyrics",
         description:      "How many lines you see at once. A long one can take up two",
         kind:             SettingKind::Number {
            default: 3.0,
            min:     1.0,
            max:     10.0,
            step:    1.0,
            unit:    "",
         },
         requires_restart: false,
      },
      SettingDef {
         key:              SHOW_ALBUM,
         label:            "Show the album",
         description:      "Third line below the artist",
         kind:             SettingKind::Bool { default: true },
         requires_restart: false,
      },
      SettingDef {
         key:              HIDE_WHEN_PAUSED,
         label:            "Hide while paused",
         description:      "The player is gone until the music plays again",
         kind:             SettingKind::Bool { default: false },
         requires_restart: false,
      },
   ],
};
