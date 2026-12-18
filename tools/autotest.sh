#!/bin/bash
# Play the game headless with the test bot and keep its screenshots.
# usage: tools/autotest.sh <farm|tour> [out-dir]   (needs Xvfb; uses lavapipe when /opt/lavapipe is there)
set -u
cd "$(dirname "$0")/.."
sc=${1:-farm}
out=${2:-/tmp/embervillage-$sc}
rm -rf "$out" "$out-data"; mkdir -p "$out" "$out-data"
[ -f /opt/lavapipe/lvp_icd.json ] && export VK_ICD_FILENAMES=/opt/lavapipe/lvp_icd.json GALLIVM_PERF=no_aos_sampling LP_PERF=no_rast_linear
bin=${CARGO_TARGET_DIR:-target}/debug/embervillage
[ -x "$bin" ] || cargo build
BEVY_ASSET_ROOT=$PWD EMBERVILLAGE_DATA="$out-data" EMBERVILLAGE_AUTOTEST=$sc EMBERVILLAGE_SHOTS="$out" \
    timeout 1800 xvfb-run -a -s "-screen 0 1280x800x24" "$bin" > "$out/run.log" 2>&1
echo "exit $? · $(ls "$out"/*.png 2>/dev/null | wc -l) Bilder in $out"
grep -E "ERROR|panicked" "$out/run.log" | grep -v "No audio device" | head -5
# (the bot's own checks: every failed one, and the count)
grep -E "^CHECK.*: FAIL|^CHECKS" "$out/log.txt" 2>/dev/null
if grep -q "^CHECK.*: FAIL" "$out/log.txt" 2>/dev/null; then exit 1; fi
