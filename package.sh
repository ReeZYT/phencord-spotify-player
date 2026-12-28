#!/usr/bin/env bash
# makes the files of a release out of dist/: ./package.sh v0.3.13
#
# phencord-windows-x86_64.zip is phencord's own package with my dll in it, that
# and checksums.sha256 is what phencord looks for when it updates itself
set -euo pipefail
cd "$(dirname "$0")"

tag=$1
from=https://github.com/aerosstube/phencord/releases/download/$tag
name=phencord-windows-x86_64.zip

rm -rf release
mkdir release
cd release
curl -fsSL --retry 3 -o "$name" "$from/$name"
curl -fsSL --retry 3 -o original.sha256 "$from/checksums.sha256"
grep -E "^[0-9a-f]{64} [ *]$name\$" original.sha256 | sha256sum -c -
rm original.sha256

unzip -l "$name" | grep -q ' phencord\.dll$'
zip -q -j "$name" ../dist/phencord.dll
unzip -p "$name" phencord.dll | cmp - ../dist/phencord.dll

(cd ../dist && zip -q ../release/SpotifyPlayer-Phencord.zip phencord.dll install.cmd uninstall.cmd setup.ps1 LICENSE)
sha256sum "$name" SpotifyPlayer-Phencord.zip > checksums.sha256
cat checksums.sha256
