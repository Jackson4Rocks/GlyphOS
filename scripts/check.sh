#!/usr/bin/env bash
# Fast, non-destructive verification used before a commit / in CI.
#
#   scripts/check.sh          # assets + core/system tests + workspace compile
#   scripts/check.sh --full   # also compile and run the full workspace tests
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/lib/env.sh
source scripts/lib/env.sh

echo "==> generated assets"
python3 -m tools.glyph_assets.generate --check
python3 -m unittest tools.glyph_assets.test_generator

echo "==> core + system tests"
cargo test -p glyph-core -p glyph-system

echo "==> workspace compile"
cargo check --workspace --all-targets

if [ "${1:-}" = "--full" ]; then
    echo "==> full workspace tests"
    cargo test --workspace
fi

echo "==> ok"
