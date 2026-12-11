#!/usr/bin/env bash
# Builds the homepage into target/site; with `deploy`, sends it to saseon.xiyo.dev. The page is site/, with the fonts
# and icons this crate ships. The draft at /draft/ is built from Burrow's design/ folder, checked out beside this
# repository (or at BURROW_DESIGN).
set -euo pipefail
cd "$(dirname "$0")/.."

design="${BURROW_DESIGN:-../burrow/design}"
out=target/site

rm -rf "$out"
mkdir -p "$out/fonts" "$out/icons" "$out/draft"
cp site/* "$out/"
cp assets/fonts/*.ttf "$out/fonts/"
cp assets/icons/*.svg "$out/icons/"
pnpm --dir "$design" build
cp "$design/build/index.html" "$out/draft/index.html"

if [ "${1-}" = deploy ]; then
  vpx wrangler@4 deploy
fi
