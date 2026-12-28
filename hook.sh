#!/usr/bin/env bash
# puts the player into a phencord checkout: ./hook.sh path/to/phencord
#
# phencord changes a lot, so this touches as few of its lines as possible and
# stops if one of them isn't there anymore. everything else is in plugin/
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

# windows' media session
after $host/Cargo.toml "[target.'cfg(target_os = \"windows\")'.dependencies]" \
  'windows = { version = "0.62", features = ["Foundation", "Foundation_Collections", "Media", "Media_Control", "Storage_Streams"] }'

# lyrics with a time for every word are yaml
after $host/Cargo.toml 'serde_json.workspace = true' 'serde_yaml = "0.9"'

# the plugin itself
cat >> $host/src/plugins/mod.rs <<EOF

#[forbid(unsafe_code)]
#[path = "$player/mod.rs"]
pub mod spotify_player;
EOF
swap $host/src/plugins/registry.rs '      plugins: Vec::new(),' \
  '      plugins: vec![Box::new(super::spotify_player::SpotifyPlayer)],'
swap $host/src/plugins/registry.rs '      by_id:   HashMap::new(),' \
  '      by_id:   HashMap::from([(super::spotify_player::SPEC.id, 0)]),'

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

# clicks on the cover and the bar, dragging and hovering the volume
cat >> $host/src/ui_tap/listen.rs <<EOF

#[path = "$player/host/press.rs"]
pub(crate) mod spotify_press;
#[path = "$player/host/mouse.rs"]
pub(crate) mod spotify_mouse;
EOF
echo 'pub(crate) use listen::{spotify_mouse::attach_mouse, spotify_press::attach_press};' >> $host/src/ui_tap/mod.rs
