#!/usr/bin/env bash
# The one check. A change is done when this passes.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo nextest run --locked
cargo deny --locked check
