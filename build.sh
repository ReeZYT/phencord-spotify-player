#!/usr/bin/env bash
# builds phencord.dll with the player in it, result ends up in dist/
set -euo pipefail
cd "$(dirname "$0")"

tag=v0.3.12
src=.phencord

if [ ! -d "$src" ]; then
  git -c core.autocrlf=false clone --depth 1 -b "$tag" https://github.com/aerosstube/phencord "$src"
  git -C "$src" config core.autocrlf false
fi

# back to the plain release, otherwise the patch only applies once
git -C "$src" checkout -q -f "$tag"
git -C "$src" clean -fdq -e target
git -C "$src" apply "$PWD/phencord.patch"
cp -r plugin "$src/plugins/spotify_player"

(cd "$src" && cargo build --release -p phencord-loader)

mkdir -p dist
cp "$src/target/release/phencord.dll" install.cmd uninstall.cmd dist/
echo "done, now run dist/install.cmd"
