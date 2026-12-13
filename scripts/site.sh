#!/usr/bin/env bash
# Builds and checks both languages of the homepage in target/site. With `deploy`, sends it to saseon.xiyo.dev.
# The draft at /draft/ comes from Burrow's design/ folder beside this repository (or at BURROW_DESIGN).
# The gallery's web build is at /gallery/ (scripts/gallery-web.sh).
set -euo pipefail
cd "$(dirname "$0")/.."

design="${BURROW_DESIGN:-../burrow/design}"
out=target/site

pnpm --dir site install --frozen-lockfile
pnpm --dir site check
rm -rf "$out"
mkdir -p "$out/draft"
cp -R site/build/. "$out/"
pnpm --dir "$design" build
cp "$design/build/index.html" "$out/draft/index.html"
scripts/gallery-web.sh
cp -R target/web "$out/gallery"

if [ "${1-}" = deploy ]; then
  vpx wrangler@4 deploy
fi
