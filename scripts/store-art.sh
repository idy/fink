#!/usr/bin/env bash
# Renders the Store icon and cover into store/ and the screenshots into
# docs/screenshots/ with the app's own capture scenes. Set GIZLET_LANG=en for
# English screenshots (the defaults are Chinese) and OUT to write elsewhere.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
cargo build --locked
bin=target/debug/fink
out=${OUT:-$root}
mkdir -p "$out/store" "$out/docs/screenshots"
FINK_CAPTURE="$out/store/icon.png" FINK_SCENE=icon "$bin"
FINK_WINDOW=1280x720 FINK_CAPTURE="$out/store/cover.png" FINK_SCENE=cover "$bin"
for scene in plot library mine draw name plot-few outline formula share delete; do
    FINK_WINDOW=640x480 FINK_CAPTURE="$out/docs/screenshots/$scene.png" FINK_SCENE=$scene "$bin"
done
