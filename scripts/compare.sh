#!/usr/bin/env bash
# The last comparison, for a release pull request or when asked; a change of look is otherwise checked with the text
# snapshots the tests leave. Draws the gallery headless with Metal (the renderer and text system its window uses) on the
# base, `main` unless a ref is given, and on this checkout, in every scheme and look, and puts side by side, the base on
# the left, only the pictures that changed, in target/compare/changed. With --attach it attaches them to this branch's
# pull request. macOS only: GPUI 0.3.0 has no headless renderer on Windows.
#   scripts/compare.sh [ref] [--attach]
set -euo pipefail
cd "$(dirname "$0")/.."

base_ref=main
attach=false
for arg in "$@"; do
  case "$arg" in
    --attach) attach=true ;;
    *) base_ref=$arg ;;
  esac
done

root=$PWD
compare=$root/target/compare
tree=$compare/tree
if [ -e "$tree" ]; then
  git worktree remove --force "$tree"
fi
rm -rf "$compare"
mkdir -p "$compare/base" "$compare/head"
git worktree add --quiet --detach "$tree" "$base_ref"
trap 'git worktree remove --force "$tree"' EXIT

# Draws the pictures of the checkout at $1 into $2, one for each scheme and look. Both checkouts build into this one's
# target folder, so what they share is built once.
pictures() {
  for scheme in saseon silseon gwangseon; do
    (cd "$1" && SASEON_SCHEME=$scheme CARGO_TARGET_DIR="$root/target" \
      cargo test --quiet -p saseon-gallery --lib -- --ignored macos_pictures)
    for look in light dark; do
      cp "$1/target/shots/macos-$look.png" "$2/$scheme-$look.png"
    done
  done
}

pictures "$tree" "$compare/base"
pictures "$root" "$compare/head"
cargo test --quiet -p saseon-gallery --lib -- --ignored compare_pictures

shopt -s nullglob
changed=("$compare"/changed/*.png)
if [ ${#changed[@]} -eq 0 ]; then
  echo "No picture changed from $base_ref."
  exit 0
fi
echo "Changed from $base_ref, before on the left:"
printf '  %s\n' "${changed[@]}"
if $attach; then
  args=()
  for picture in "${changed[@]}"; do
    name=$(basename "$picture" .png)
    args+=(--attach "$picture#$name: $base_ref on the left, this branch on the right")
  done
  gh pr edit "$(gh pr view --json number --jq .number)" "${args[@]}"
fi
