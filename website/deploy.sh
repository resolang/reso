#!/bin/sh
# Build the website (website/build.sh, into site/) and upload it to resolang.dev,
# which Caddy serves as static files from ~/caddyroot/resolang_dev/public on face.
#   website/deploy.sh             build and upload, listing what changed (no prompt)
#   website/deploy.sh --dry-run   build and show what would change; upload nothing
# Files on the server that are not in the build are deleted (rsync --delete), so
# the destination is fixed here and a missing or half-built site is never uploaded.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
# Relative to lynn's home on face (rsync's default), so no "~" to expand.
dest="lynn@face:caddyroot/resolang_dev/public/"

case "${1:-}" in
  "") dry=no ;;
  --dry-run) dry=yes ;;
  *) echo "usage: website/deploy.sh [--dry-run]" >&2; exit 2 ;;
esac

site="$root/site"
"$root/website/build.sh" "$site"
# Never mirror a missing or half-built folder: --delete would empty the server.
for f in index.html .reso-website-build editor/index.html player/index.html book/index.html book/palettes/reso-12.gpl palette.html examples.html components.js computer.html computer.js palettes/reso-48.gpl; do
  [ -f "$site/$f" ] || { echo "deploy.sh: $site/$f is missing; not uploading" >&2; exit 1; }
done

# The _bg.wasm.js files are the wasm as base64, loaded only by pages opened from
# file://. Excluded files are also left alone on the server.
mirror() { rsync -rlptvz --delete --exclude '*_bg.wasm.js' --exclude .reso-website-build "$@" "$site/" "$dest"; }

if [ "$dry" = yes ]; then
  echo "== Changes to $dest (dry run; nothing uploaded):"
  mirror --dry-run --itemize-changes
else
  echo "== Uploading to $dest:"
  mirror --itemize-changes
fi
