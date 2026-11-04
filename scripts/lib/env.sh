#!/usr/bin/env bash
# Shared build environment for source checkouts.
# gtk4-layer-shell is often built into ~/.local when the distro package is
# unavailable (see scripts/setup-gtk4-layer-shell.sh). Prepend it without
# clobbering an existing environment.
set -euo pipefail

if [ -d "${HOME}/.local/lib/pkgconfig" ]; then
    export PKG_CONFIG_PATH="${HOME}/.local/lib/pkgconfig${PKG_CONFIG_PATH:+:${PKG_CONFIG_PATH}}"
fi
if [ -d "${HOME}/.local/lib" ]; then
    export LD_LIBRARY_PATH="${HOME}/.local/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"
fi
