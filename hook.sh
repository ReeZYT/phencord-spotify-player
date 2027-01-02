#!/usr/bin/env bash
# puts the player, the soundboard, the animations and better customrpc into a phencord checkout:
#   ./hook.sh path/to/phencord
#
# phencord changes a lot, so this touches as few of its lines as possible and
# stops if one of them isn't there anymore. everything else is in
# plugin/, soundboard/, animations/ and better-rpc/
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

rm -rf plugins/better_rpc
cp -r "$here/better-rpc/plugin" plugins/better_rpc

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
#[forbid(unsafe_code)]
#[path = "../../../../plugins/better_rpc/mod.rs"]
pub mod better_rpc;
EOF
swap $host/src/plugins/registry.rs '      plugins: Vec::new(),' \
  '      plugins: vec![Box::new(super::spotify_player::SpotifyPlayer), Box::new(super::soundboard::Soundboard), Box::new(super::animations::Animations), Box::new(super::better_rpc::BetterRpc)],'
swap $host/src/plugins/registry.rs '      by_id:   HashMap::new(),' \
  '      by_id:   HashMap::from([(super::spotify_player::SPEC.id, 0), (super::soundboard::SPEC.id, 1), (super::animations::SPEC.id, 2), (super::better_rpc::SPEC.id, 3)]),'

# what others see, phencord only lets its .wasm plugins change that
cat >> $host/src/wasm_bridge/mod.rs <<'EOF'

type BetterRpcActivity = phencord_sdk::types_v2_system::CustomRpcSnapshot;
/// What is shown, and how many people play together. phencord has no place for that.
static BETTER_RPC_PARTY: std::sync::Mutex<Option<(BetterRpcActivity, [u32; 2])>> = std::sync::Mutex::new(None);

/// Returns whether phencord took it. `None` takes it away again.
pub(crate) fn show_better_rpc(activity: Option<&BetterRpcActivity>, party: Option<[u32; 2]>) -> bool {
   *BETTER_RPC_PARTY.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = activity.cloned().zip(party);
   v2_backend_policy::update_custom_rpc(crate::plugins::better_rpc::SPEC.id, activity).is_ok()
}

/// `None` if this is from another plugin.
fn better_rpc_party(activity: &BetterRpcActivity) -> Option<serde_json::Value> {
   let party = BETTER_RPC_PARTY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
   let (_, size) = party.as_ref().filter(|(shown, _)| shown == activity)?;
   Some(serde_json::json!({ "id": "phencord", "size": size }))
}

#[cfg(test)]
pub(crate) fn better_rpc_sent(activity: &BetterRpcActivity) -> serde_json::Value {
   v2_backend_policy::rpc::to_ipc_custom_rpc(activity).activity.unwrap_or_default()
}
EOF
swap $host/src/wasm_bridge/v2_backend_rpc.rs 'fn to_ipc_custom_rpc(snap: &CustomRpcSnapshot) -> crate::rpc_ipc::CustomRpcSnapshot {' \
  'pub(in crate::wasm_bridge) fn to_ipc_custom_rpc(snap: &CustomRpcSnapshot) -> crate::rpc_ipc::CustomRpcSnapshot {'
swap $host/src/wasm_bridge/v2_backend_policy.rs '#[path = "v2_backend_rpc.rs"] mod rpc;' \
  '#[path = "v2_backend_rpc.rs"] pub(super) mod rpc;'
swap $host/src/wasm_bridge/v2_backend_rpc.rs '   if !snap.buttons.is_empty() {' \
  '   if let Some(party) = crate::wasm_bridge::better_rpc_party(snap) {
      activity.insert("party".to_owned(), party);
   }
   if !snap.buttons.is_empty() {'

# the gear of better customrpc opens its own window
swap $host/src/gpui/dispatch.rs '         open_modal(PluginModal::PluginInfo(plugin_id));' \
  '         if !crate::plugins::better_rpc::open_settings(&plugin_id) {
            open_modal(PluginModal::PluginInfo(plugin_id));
         }'
after $host/src/gpui/modal_plugin.rs '   sections.extend(b.plugin_modal_notice(spec.id));' \
  '   sections.extend(crate::plugins::better_rpc::hint(spec.id).map(|hint| b.note(hint)));'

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

# where elements are, to find out what belongs together
cat >> $host/src/ui_tap/node.rs <<EOF

impl Ancestors<'_> {
   pub(super) fn places(&self) -> impl Iterator<Item = usize> + '_ {
      self.inters.iter().map(|inter| *inter as usize)
   }
}

impl UiNode<'_> {
   /// What this one and everything around it is called, and the numbers of that.
   pub(crate) fn all_names(&self) -> Vec<(String, Option<u64>)> {
      let (id, automation, _) = self.names();
      let own = id.map(|id| (id.name, id.number)).into_iter().chain(automation.map(|name| (name, None)));
      let around = self.ancestors.names().filter_map(|(_, automation, _)| Some((automation?, None)));
      let divs = self.ancestors.names().filter_map(|(id, ..)| id.map(|id| (id.name, id.number)));
      let path = self.ancestors.ids().map(|id| (id.name, id.number));
      own.chain(path).chain(divs).chain(around).map(|(name, number)| (name.to_owned(), number)).collect()
   }

   /// Of this one and everything around it, nearest first. Only to compare them.
   pub(crate) fn places(&self) -> Vec<usize> {
      std::iter::once(self.inter as usize).chain(self.ancestors.places()).collect()
   }
}
EOF
cat >> $host/src/ui_tap/text.rs <<EOF

impl UiText<'_> {
   /// Of everything around it, nearest first. Only to compare them.
   pub(crate) fn places(&self) -> Vec<usize> {
      self.ancestors.places().collect()
   }
}
EOF

# what somebody plays can be saved as a preset, in the menu of that in their profile
# and the player wants to know when you change your linked accounts
swap $host/src/plugin_bus/presence.rs '      "GUILD_MEMBER_LIST_UPDATE" => return crate::plugins::is_active("memberCount"),' \
  '      "GUILD_MEMBER_LIST_UPDATE" => {
         return crate::plugins::is_active("memberCount") || crate::plugins::is_active("betterCustomRPC");
      },
      "GUILD_MEMBERS_CHUNK" => return crate::plugins::is_active("betterCustomRPC"),
      "USER_CONNECTIONS_UPDATE" => return crate::plugins::is_active("spotifyPlayer"),'
swap $host/src/menus/targets.rs '   if !summary.has_named_item_ids {' \
  '   if !summary.has_named_item_ids && crate::plugins::better_rpc::is_card_menu(&summary.existing_labels) {
      let mut t = MenuTarget::new(MenuKind::Role);
      t.menu_id = Some(crate::plugins::better_rpc::CARD_MENU.to_owned());
      return vec![t];
   }
   if !summary.has_named_item_ids {'

# the big player, the soundboard and better customrpc, over everything else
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
