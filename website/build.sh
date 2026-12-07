#!/bin/sh
# Build the website into a folder (default: site/ at the repository root):
#   the pages from website/, the editor in editor/, the player in player/,
#   and the fonts, GIFs, screenshots and circuits they use.
# Needs trunk and the wasm32-unknown-unknown target.
# Try it: website/build.sh && python3 -m http.server -d site
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-"$root/site"}
case "$out" in /*) ;; *) out="$(pwd)/$out" ;; esac

rm -rf "$out"
mkdir -p "$out/fonts" "$out/images" "$out/circuits"

cp "$root/website/index.html" "$root/website/style.css" "$root/website/site.js" "$root/website/circuit.svg" "$out/"
cp "$root"/crates/reso-editor/assets/fonts/*.ttf "$out/fonts/"

cp "$root/reso_logo.gif" "$root/book/src/images/demo.gif" "$root/examples/life/life_glider_8x8.gif" \
   "$root"/book/src/images/crossing_plus_16x.png "$root"/book/src/images/crossing_recolor_16x.png \
   "$root"/book/src/images/editor_light.png "$root"/book/src/images/editor_dark.png "$out/images/"
cp "$root/reso_logo.png" "$root/crates/reso/src/testing/demo_all_features.png" \
   "$root/examples/life/life_glider_8x8.png" "$out/circuits/"

cd "$root/crates/reso-editor"
trunk build --release --public-url ./ --dist "$out/editor"
trunk build player.html --release --public-url ./ --dist "$out/player"
