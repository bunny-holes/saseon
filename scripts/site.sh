#!/usr/bin/env bash
# Builds the homepage into target/site; with `deploy`, sends it to saseon.xiyo.dev. The page is the SvelteKit app in
# site/, checked before it is built. The draft at /draft/ is built from Burrow's design/ folder, checked out beside this
# repository (or at BURROW_DESIGN); the gallery's web build is at /gallery/ (scripts/gallery-web.sh).
set -euo pipefail
cd "$(dirname "$0")/.."

design="${BURROW_DESIGN:-../burrow/design}"
out=target/site

pnpm --dir site install --frozen-lockfile
pnpm --dir site check
pnpm --dir site build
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
