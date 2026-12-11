#!/usr/bin/env bash
# The one check. A change is done when this passes.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo nextest run --workspace --locked
cargo deny --locked check

# The homepage: Svelte and TypeScript types, then formatting and lint.
pnpm --dir site install --frozen-lockfile
pnpm --dir site check
