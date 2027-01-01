#!/usr/bin/env bash
# puts the player, the soundboard and the animations into a phencord checkout:
#   ./hook.sh path/to/phencord
#
# phencord changes a lot, so this touches as few of its lines as possible and
# stops if one of them isn't there anymore. everything else is in
# plugin/, soundboard/ and animations/
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
cd "$1"

host=crates/phencord-host
player=../../../../plugins/spotify_player

# the line has to be there exactly once
only_once() {
  local n
  n=$(grep -cxF -- "$2" "$1" || true)
  if [ "$n" != 1 ]; then
    echo "$1: expected this line once, found it $n times: $2" >&2
    exit 1
  fi
}

# after <file> <line> <new line>
after() {
  only_once "$1" "$2"
  LINE="$2" NEW="$3" awk '{ print } $0 == ENVIRON["LINE"] { print ENVIRON["NEW"] }' "$1" > "$1.tmp"
  mv "$1.tmp" "$1"
}

# swap <file> <line> <new line>
swap() {
  only_once "$1" "$2"
  LINE="$2" NEW="$3" awk '$0 == ENVIRON["LINE"] { print ENVIRON["NEW"]; next } { print }' "$1" > "$1.tmp"
  mv "$1.tmp" "$1"
}

rm -rf plugins/spotify_player
cp -r "$here/plugin" plugins/spotify_player

# the soundboard, build.sh builds its mixer first
mixer="$here/soundboard/mixer"
if [ ! -f "$mixer/mixer.dll" ]; then
  echo "$mixer/mixer.dll is missing, build.sh makes it" >&2
  exit 1
fi
rm -rf plugins/soundboard
cp -r "$here/soundboard/plugin" plugins/soundboard
cp "$mixer/mixer.dll" "$mixer/src/shared.rs" plugins/soundboard/

rm -rf plugins/animations
cp -r "$here/animations/plugin" plugins/animations

# windows' media session
after $host/Cargo.toml "[target.'cfg(target_os = \"windows\")'.dependencies]" \
  'windows = { version = "0.62", features = ["Foundation", "Foundation_Collections", "Media", "Media_Control", "Storage_Streams", "System_UserProfile"] }
# the sound of spotify, for the effects of the bar
wasapi = "0.28"
# spotify in the background has to end together with discord
win32job = "2.1"'

# lyrics with a time for every word are yaml
after $host/Cargo.toml 'serde_json.workspace = true' 'serde_yaml = "0.9"
# talks to spotify in the background
tungstenite = { version = "0.30", default-features = false, features = ["handshake"] }
# for the login at spotify
base64.workspace = true
# makes covers of playlists smaller
image.workspace = true
sha2.workspace = true
url = "2.5"
# reads the files of the soundboard
symphonia = { version = "0.5", default-features = false, features = ["aac", "flac", "isomp4", "mp3", "ogg", "pcm", "vorbis", "wav"] }'

# the plugins themselves
cat >> $host/src/plugins/mod.rs <<EOF

#[forbid(unsafe_code)]
#[path = "$player/mod.rs"]
pub mod spotify_player;
#[cfg(all(target_os = "windows", not(test)))]
#[path = "$player/host/open_file.rs"]
pub(crate) mod spotify_open_file;
#[deny(unsafe_code)]
#[path = "../../../../plugins/soundboard/mod.rs"]
pub mod soundboard;
#[forbid(unsafe_code)]
#[path = "../../../../plugins/animations/mod.rs"]
pub mod animations;
EOF
swap $host/src/plugins/registry.rs '      plugins: Vec::new(),' \
  '      plugins: vec![Box::new(super::spotify_player::SpotifyPlayer), Box::new(super::soundboard::Soundboard), Box::new(super::animations::Animations)],'
swap $host/src/plugins/registry.rs '      by_id:   HashMap::new(),' \
  '      by_id:   HashMap::from([(super::spotify_player::SPEC.id, 0), (super::soundboard::SPEC.id, 1), (super::animations::SPEC.id, 2)]),'

# its boxes, pictures and buttons
after plugins/api/ui.rs 'pub enum Ui {' \
  '   SpotifyPart(Box<crate::plugins::spotify_player::parts::Part>),'
after $host/src/gpui/ui_kit.rs '      Some(match ui {' \
  '         Ui::SpotifyPart(part) => self.ui_part(part, plugin)?,'
cat >> $host/src/gpui/ui_kit.rs <<EOF

#[path = "$player/host/draw.rs"]
mod spotify_draw;
EOF

# requests through discord, only needed until phencord fixes it itself
actions=$host/src/actions
if grep -q 'u64; 0x54\]' $actions/rest.rs; then
  grep -rl 'u64; 0x54\]' $actions | while read -r file; do
    sed -i 's/u64; 0x54\]/u64; 0x57]/' "$file"
  done
  after $actions/rest.rs '         init_default_request_options(&mut (*fut).opts);' \
    '         spotify_rest_fix::update(&mut (*fut).opts, opts_drop_fn);'
  cat >> $actions/rest.rs <<EOF

#[path = "$player/host/rest_fix.rs"]
mod spotify_rest_fix;
EOF
fi

# clicks on the cover and the bar, dragging and hovering the volume, shortcuts
cat >> $host/src/ui_tap/listen.rs <<EOF

#[path = "$player/host/press.rs"]
pub(crate) mod spotify_press;
#[path = "$player/host/mouse.rs"]
pub(crate) mod spotify_mouse;
#[cfg(all(target_os = "windows", not(test)))]
#[path = "$player/host/hotkeys.rs"]
pub(crate) mod spotify_hotkeys;
EOF
echo 'pub(crate) use listen::{spotify_mouse::{attach_mouse, is_still_hovered, take_pressed}, spotify_press::{attach_press, is_main_window}};
#[cfg(all(target_os = "windows", not(test)))]
pub(crate) use listen::spotify_hotkeys::set_hotkeys;' >> $host/src/ui_tap/mod.rs

# moving and fading what discord draws, for the animations
cat >> $host/src/ui_tap/node.rs <<EOF

#[path = "../../../../plugins/animations/host/look.rs"]
mod animations_look;
EOF

# the big player and the soundboard, over everything else
detours=$host/src/settings/detours.rs
after $detours '   unsafe { orig(sret, self_ptr, viewport, layer_mask, window, cx) };' \
  '   // SAFETY: Discord just made this list for `window`.
   if unsafe { spotify_overlay::add(sret, window) } {
      return sret;
   }'
cat >> $detours <<EOF

#[path = "$player/host/overlay.rs"]
mod spotify_overlay;
EOF

# its search field, phencord's own ones only work in the settings
input=$host/src/native_input
after $input/state.rs 'pub enum InputField {' '   SpotifySearch,'
swap $host/src/gpui/cache.rs '      InputField::PluginSearch => {' \
  '      InputField::PluginSearch | InputField::SpotifySearch => {'
swap $host/src/gpui/dispatch.rs '            InputField::PluginSearch => "",' \
  '            InputField::PluginSearch | InputField::SpotifySearch => "",'
swap $input/state.rs '   if !crate::settings::is_open() {' \
  '   if !crate::settings::is_open() && !crate::plugins::spotify_player::takes_keys() {'
after $input/state.rs '      crate::settings::refresh_cached_ui();' \
  '      crate::plugins::spotify_player::on_typed();'
swap $input/windows.rs '            if !has_any_focus() {' \
  '            if crate::plugins::spotify_player::on_key(wparam, GetKeyState(0x10) < 0, lparam & (1 << 30) != 0) {
               return true;
            }
            if !has_any_focus() {'

# all keys while it's open, or discord takes them for the chat behind it
after $input/windows.rs '         no_f1::sync();' '         spotify_keys::watch();'
swap $input/windows.rs '   if msg == WM_NCDESTROY {' \
  '   let msg = spotify_keys::original(msg);
   if msg == WM_NCDESTROY {'
cat >> $input/windows.rs <<EOF

#[path = "$player/host/keys.rs"]
mod spotify_keys;
EOF
