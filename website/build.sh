#!/bin/sh
# Build the website into a folder (default: site/ at the repository root):
#   the pages from website/, the editor in editor/, the player in player/,
#   and the fonts, GIFs, screenshots and circuits they use.
# Needs trunk and the wasm32-unknown-unknown target.
# Try it: website/build.sh, then open site/index.html, or serve it: python3 -m http.server -d site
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

# The circuits as base64, for links that carry the circuit (#png=), which work from the disk too
python3 - "$out/circuits" > "$out/circuits.js" <<'PY'
import base64, pathlib, sys
print("// Made by website/build.sh: each circuit as base64url, for #png= links.")
print("window.resoCircuits = {")
for f in sorted(pathlib.Path(sys.argv[1]).glob("*.png")):
    print(f'  "circuits/{f.name}": "{base64.urlsafe_b64encode(f.read_bytes()).decode().rstrip("=")}",')
print("};")
PY

# The editor and player. Trunk.toml makes their paths relative and their pages work from the disk.
cd "$root/crates/reso-editor"
trunk build --release --dist "$out/editor"
trunk build player.html --release --dist "$out/player"
