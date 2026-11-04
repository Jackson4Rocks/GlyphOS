#!/usr/bin/env bash
# Reproducible build: assets first, then the Rust workspace.
#
#   scripts/build.sh            # debug build
#   scripts/build.sh --release  # release build
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/lib/env.sh
source scripts/lib/env.sh

python3 -m tools.glyph_assets.generate
if [ "${1:-}" = "--release" ]; then
    cargo build --release --workspace
else
    cargo build --workspace "$@"
fi
