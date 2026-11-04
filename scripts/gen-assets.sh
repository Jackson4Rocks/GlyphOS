#!/usr/bin/env bash
# Regenerate every SVG asset from tools/glyph_assets (stdlib only).
set -euo pipefail
cd "$(dirname "$0")/.."

if [ "${1:-}" = "--check" ]; then
    exec python3 -m tools.glyph_assets.generate --check
fi
python3 -m tools.glyph_assets.generate "$@"
