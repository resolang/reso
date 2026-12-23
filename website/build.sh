#!/bin/sh
# Build the website into a folder (default: site/ at the repository root):
#   the pages from website/, the palette files in palettes/, the editor in editor/, the player in player/,
#   and the fonts, GIFs, images and circuits they use.
# Needs trunk, mdbook and the wasm32-unknown-unknown target.
# Try it: website/build.sh, then open site/index.html, or serve it: python3 -m http.server -d site
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-"$root/site"}
case "$out" in /*) ;; *) out="$(pwd)/$out" ;; esac

# The folder is wiped before each build, so only ever wipe one this script made:
# it must be missing, empty, or hold the marker file written below.
marker=.reso-website-build
if [ -e "$out" ] || [ -L "$out" ]; then
  if [ ! -d "$out" ] || [ -L "$out" ]; then
    echo "build.sh: $out exists and is not a folder; not touching it" >&2; exit 1
  fi
  if [ -n "$(ls -A "$out")" ] && [ ! -f "$out/$marker" ]; then
    echo "build.sh: $out is not empty and was not made by build.sh; not deleting it" >&2; exit 1
  fi
  rm -rf "$out"
fi
mkdir -p "$out/fonts" "$out/images" "$out/circuits/components" "$out/images/parts" "$out/palettes"
echo "Made by website/build.sh, which deletes this folder on the next build." > "$out/$marker"

cp "$root/website/index.html" "$root/website/examples.html" "$root/website/computer.html" "$root/website/palette.html" "$root/website/palette-reserved.html" "$root/website/style.css" "$root/website/site.js" "$root/website/sides-light.svg" "$root/website/sides-dark.svg" "$out/"
# The favicon (made by crates/reso-editor/gen_icons.py)
cp "$root/crates/reso-editor/assets/icons/favicon.ico" "$out/"
cp "$root"/crates/reso-editor/assets/fonts/*.ttf "$out/fonts/"
# The palette downloads (made by website/gen_palettes.py), for palette.html and palette-reserved.html
cp "$root"/book/src/palettes/* "$out/palettes/"

cp "$root/reso_logo.gif" "$root/book/src/images/demo.gif" "$root/examples/seven_segment/seven_segment.gif" \
   "$root"/book/src/images/crossing_plus_16x.png "$root"/book/src/images/crossing_recolor_16x.png \
   "$root"/examples/basics/*.gif "$out/images/"
cp "$root/reso_logo.png" "$root/crates/reso/src/testing/demo_all_features.png" \
   "$root/examples/seven_segment/seven_segment.png" "$root"/examples/basics/*.png "$out/circuits/"
# The examples page's boards, and the components they are made of (made by
# cargo run -p reso-editor --example boards; a test checks they are up to date)
cp "$root"/examples/components/*.png "$out/circuits/components/"
cp "$root/examples/life/life_tile.png" "$root/examples/life/life_glider_7x13.png" "$out/circuits/components/" # made by gen_life.py
mkdir -p "$out/circuits/computer" && mv "$out"/circuits/components/computer_*.png "$out/circuits/computer/" # has a page of its own
cp "$root"/examples/components/parts/*.png "$out/images/parts/"

# The circuits as base64, for links that carry the circuit (#png=), which work from the disk too:
# circuits.js for the home page, components.js for the examples page, computer.js for the computer
base64_of() { python3 - "$out" "$1" <<'PY'
import base64, pathlib, sys
out, folder = pathlib.Path(sys.argv[1]), sys.argv[2]
print("// Made by website/build.sh: each circuit as base64url, for #png= links.")
print("window.resoCircuits = Object.assign(window.resoCircuits || {}, {")
for f in sorted((out / folder).glob("*.png")):
    print(f'  "{folder}/{f.name}": "{base64.urlsafe_b64encode(f.read_bytes()).decode().rstrip("=")}",')
print("});")
PY
}
base64_of circuits > "$out/circuits.js"
base64_of circuits/components > "$out/components.js"
base64_of circuits/computer > "$out/computer.js"

# The book (mdbook), at book/: its pages, images and the palette files in book/palettes/
mdbook build "$root/book" --dest-dir "$out/book"

# The editor and player. Trunk.toml makes their paths relative and their pages work from the disk.
cd "$root/crates/reso-editor"
trunk build --release --dist "$out/editor"
trunk build player.html --release --dist "$out/player"
