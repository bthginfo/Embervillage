#!/bin/bash
# Raise the version everywhere it stands (Cargo.toml, Android) and put a changelog entry on top.
# usage: tools/release.sh 0.2.0 "Was sich für Spieler geändert hat (eine Zeile je Punkt, mit ; getrennt)"
set -euo pipefail
cd "$(dirname "$0")/.."
new=$1
notes=${2:-}
old=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
sed -i "0,/^version = \"$old\"/s//version = \"$new\"/" Cargo.toml
code=$(sed -n 's/^versionCode=//p' android/gradle.properties)
sed -i "s/^versionCode=.*/versionCode=$((code + 1))/; s/^versionName=.*/versionName=$new/" android/gradle.properties
if [ -n "$notes" ]; then
    entry="## $new ($(date +%Y-%m-%d))"$'\n\n'
    IFS=';' read -ra parts <<< "$notes"
    for p in "${parts[@]}"; do entry+="- $(echo "$p" | sed 's/^ *//')"$'\n'; done
    { head -2 CHANGELOG.md; echo "$entry"; tail -n +3 CHANGELOG.md; } > CHANGELOG.md.new && mv CHANGELOG.md.new CHANGELOG.md
fi
echo "$old -> $new (versionCode $((code + 1)))"
