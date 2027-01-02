#!/usr/bin/env bash
# builds phencord.dll with the player, the soundboard, the animations and better customrpc in it, result ends up in dist/
#
#   ./build.sh            newest phencord release
#   ./build.sh v0.3.13    exactly that one
set -euo pipefail
cd "$(dirname "$0")"

repo=https://github.com/aerosstube/phencord
src=.phencord

tag=${1:-$(git ls-remote --tags --refs "$repo" 'v*' | sed 's|.*/||' |
  grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | sort -V | tail -n 1)}

if [ ! -d "$src/.git" ]; then
  git init -q "$src"
  git -C "$src" config core.autocrlf false
  git -C "$src" remote add origin "$repo"
fi
git -C "$src" fetch -q --depth 1 origin "refs/tags/$tag"
git -C "$src" checkout -q -f FETCH_HEAD
git -C "$src" clean -fdq -e target

# the soundboard brings this along, discord's voice program loads it
(cd soundboard/mixer && cargo build --release --target x86_64-pc-windows-msvc)
cp soundboard/mixer/target/x86_64-pc-windows-msvc/release/soundboard_mixer.dll soundboard/mixer/mixer.dll
./hook.sh "$src"

# phencord shows these two and compares them when it looks for updates
export PHENCORD_BUILD_CHANNEL=beta
PHENCORD_BUILD_COMMIT=$(git -C "$src" rev-parse --short=7 HEAD)
export PHENCORD_BUILD_COMMIT

if [ -n "${RUN_TESTS:-}" ]; then
  (cd "$src" && cargo test -p phencord-host --lib spotify_player)
  (cd "$src" && cargo test -p phencord-host --lib soundboard)
  (cd "$src" && cargo test -p phencord-host --lib animations)
  (cd "$src" && cargo test -p phencord-host --lib better_rpc)
  (cd soundboard/mixer && cargo test)
fi
(cd "$src" && cargo build --release -p phencord-loader)

mkdir -p dist
cp "$src/target/release/phencord.dll" setup/* LICENSE dist/
echo "done, $tag is in dist/. now run dist/install.cmd"
