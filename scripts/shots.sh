#!/usr/bin/env bash
# Puts the pictures in target/shots on the site as WebP. They are taken at a release, for the homepage; a change of look
# is checked with the text snapshots the tests leave, and the last comparison is scripts/compare.sh. They are taken with:
#   macOS    cargo test -p saseon-gallery --lib -- --ignored macos_pictures
#   iOS      scripts/gallery-ios.sh shots
#   Linux    scripts/gallery-linux-shots.sh, on a Linux machine
#   Windows  scripts/gallery-windows-shots.ps1, in the signed-in person's session
#   Web      target/web (scripts/gallery-web.sh) in Chrome, 960 by 870 at scale 2
set -euo pipefail
cd "$(dirname "$0")/.."

mkdir -p site/static/shots
for picture in target/shots/*.png; do
  name=$(basename "$picture" .png)
  cwebp -quiet -q 90 -m 6 "$picture" -o "site/static/shots/$name.webp"
done
