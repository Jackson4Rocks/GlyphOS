#!/usr/bin/env bash
# Run GlyphOS inside a disposable nested wlroots session.
#
#   scripts/nested/run-nested.sh              # headless + screenshot (safest)
#   scripts/nested/run-nested.sh x11          # Xephyr + X11 backend
#   scripts/nested/run-nested.sh wayland      # nested inside the current session
#   KEEP=1 scripts/nested/run-nested.sh       # leave it running for manual QA
#
# Nothing here writes to the host's config, font cache or notification bus:
# HOME / XDG_* are redirected to a temporary tree, D-Bus is a private session,
# and the compositor is a throwaway child process. The host desktop is never
# touched. Requires labwc or sway (wlr-layer-shell capable).
set -euo pipefail
cd "$(dirname "$0")/../.."
# shellcheck source=scripts/lib/env.sh
source scripts/lib/env.sh

MODE="${1:-headless}"
KEEP="${KEEP:-0}"
ROOT="$(mktemp -d "${TMPDIR:-/tmp}/glyphos-nested.XXXXXX")"
LOG="$ROOT/nested.log"
: >"$LOG"

cleanup() {
    local code=$?
    if [ -n "${SHELL_PID:-}" ]; then kill "$SHELL_PID" 2>/dev/null || true; fi
    if [ -n "${COMP_PID:-}" ]; then kill "$COMP_PID" 2>/dev/null || true; fi
    if [ -n "${XEPHYR_PID:-}" ]; then kill "$XEPHYR_PID" 2>/dev/null || true; fi
    wait 2>/dev/null || true
    echo "==> nested session log: $LOG"
    if [ -f "$ROOT/glyphos.png" ]; then
        echo "==> screenshot: $ROOT/glyphos.png"
        echo "==> runtime kept for inspection: $ROOT"
    fi
    exit "$code"
}
trap cleanup EXIT INT TERM

echo "==> building shell + ctl"
cargo build -q -p glyph-shell -p glyphctl
SHELL_BIN="$PWD/target/debug/glyph-shell"
CTL_BIN="$PWD/target/debug/glyphctl"

COMPOSITOR="${COMPOSITOR:-}"
if [ -z "$COMPOSITOR" ]; then
    if command -v labwc >/dev/null; then
        COMPOSITOR=labwc
    elif command -v sway >/dev/null; then
        COMPOSITOR=sway
    else
        echo "error: install labwc (preferred) or sway: wlroots + layer-shell required" >&2
        echo "  Arch: sudo pacman -S labwc grim wayland-utils" >&2
        echo "  Debian: sudo apt install labwc grim wayland-utils" >&2
        exit 2
    fi
fi
echo "==> compositor: $COMPOSITOR · mode: $MODE"

# Private identity/filesystem. Assets are compile-time repo-relative, so the
# shell still finds fonts and wallpapers without touching the host HOME.
export HOME="$ROOT/home"
export XDG_CONFIG_HOME="$ROOT/config"
export XDG_DATA_HOME="$ROOT/data"
export XDG_CACHE_HOME="$ROOT/cache"
export XDG_STATE_HOME="$ROOT/state"
export XDG_RUNTIME_DIR="$ROOT/runtime"
mkdir -p "$HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$XDG_CACHE_HOME" \
    "$XDG_STATE_HOME" "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"

write_compositor_config() {
    case "$COMPOSITOR" in
        sway)
            mkdir -p "$XDG_CONFIG_HOME/sway"
            cat >"$XDG_CONFIG_HOME/sway/config" <<'EOF'
output * bg #000000 solid_color
default_border pixel 1
EOF
            ;;
        labwc)
            mkdir -p "$XDG_CONFIG_HOME/labwc"
            cat >"$XDG_CONFIG_HOME/labwc/rc.xml" <<'EOF'
<?xml version="1.0"?>
<openbox_config xmlns="http://openbox.org/3.4/rc">
  <theme><name>Clearlooks</name></theme>
</openbox_config>
EOF
            ;;
    esac
}

launch_compositor() {
    case "$COMPOSITOR" in
        sway)
            sway -c "$XDG_CONFIG_HOME/sway/config" >>"$LOG" 2>&1 &
            ;;
        labwc)
            # labwc reads $XDG_CONFIG_HOME/labwc/rc.xml automatically.
            labwc >>"$LOG" 2>&1 &
            ;;
    esac
    COMP_PID=$!
}

wait_for_any_socket() {
    local tries=100
    for _ in $(seq 1 "$tries"); do
        for socket in "$XDG_RUNTIME_DIR"/wayland-*; do
            if [ -S "$socket" ]; then
                basename "$socket"
                return 0
            fi
        done
        if ! kill -0 "$COMP_PID" 2>/dev/null; then
            echo "error: compositor exited; see $LOG" >&2
            return 1
        fi
        sleep 0.1
    done
    echo "error: timed out waiting for a Wayland socket" >&2
    return 1
}

write_compositor_config

case "$MODE" in
    headless)
        export WLR_BACKENDS=headless
        export WLR_HEADLESS_OUTPUTS=1
        export WLR_RENDERER=pixman
        export WLR_LIBINPUT_NO_DEVICES=1
        launch_compositor
        WAYLAND_DISPLAY="$(wait_for_any_socket)"
        export WAYLAND_DISPLAY
        ;;
    x11)
        if ! command -v Xephyr >/dev/null; then
            echo "error: Xephyr is required for mode=x11 (xorg-xephyr)" >&2
            exit 2
        fi
        DISPLAY_NUM=99
        while [ -e "/tmp/.X11-unix/X$DISPLAY_NUM" ]; do DISPLAY_NUM=$((DISPLAY_NUM + 1)); done
        Xephyr ":$DISPLAY_NUM" -screen 1600x900 -ac -noreset >>"$LOG" 2>&1 &
        XEPHYR_PID=$!
        export DISPLAY=":$DISPLAY_NUM"
        sleep 1
        export WLR_BACKENDS=x11
        export WLR_RENDERER=pixman
        export WLR_LIBINPUT_NO_DEVICES=1
        launch_compositor
        WAYLAND_DISPLAY="$(wait_for_any_socket)"
        export WAYLAND_DISPLAY
        ;;
    wayland)
        if [ -z "${WAYLAND_DISPLAY:-}" ]; then
            echo "error: mode=wayland must run inside an existing Wayland session" >&2
            exit 2
        fi
        HOST_RUNTIME="${XDG_RUNTIME_DIR:?}"
        HOST_DISPLAY="$WAYLAND_DISPLAY"
        # The nested compositor connects to the host socket, then creates a
        # new socket of its own. Bridge that socket into our private runtime.
        export WLR_BACKENDS=wayland
        export WLR_RENDERER=pixman
        export XDG_RUNTIME_DIR="$HOST_RUNTIME"
        export WAYLAND_DISPLAY="$HOST_DISPLAY"
        before="$(find "$HOST_RUNTIME" -maxdepth 1 -name 'wayland-*' -printf '%f\n' | sort)"
        launch_compositor
        socket=""
        for _ in $(seq 1 100); do
            after="$(find "$HOST_RUNTIME" -maxdepth 1 -name 'wayland-*' -printf '%f\n' | sort)"
            socket="$(comm -13 <(echo "$before") <(echo "$after") | tail -1)"
            [ -n "$socket" ] && [ -S "$HOST_RUNTIME/$socket" ] && break
            sleep 0.1
        done
        if [ -z "$socket" ]; then
            echo "error: nested compositor did not create a Wayland socket" >&2
            exit 1
        fi
        export XDG_RUNTIME_DIR="$ROOT/runtime"
        ln -sf "$HOST_RUNTIME/$socket" "$XDG_RUNTIME_DIR/$socket"
        export WAYLAND_DISPLAY="$socket"
        ;;
    *)
        echo "usage: $0 [headless|x11|wayland]" >&2
        exit 2
        ;;
esac

echo "==> verifying wlr-layer-shell"
if command -v wayland-info >/dev/null; then
    if ! wayland-info | grep -q zwlr_layer_shell_v1; then
        echo "error: compositor does not advertise wlr-layer-shell" >&2
        exit 1
    fi
fi

echo "==> launching glyph-shell (private D-Bus session)"
if command -v dbus-run-session >/dev/null; then
    dbus-run-session -- "$SHELL_BIN" >>"$LOG" 2>&1 &
else
    "$SHELL_BIN" >>"$LOG" 2>&1 &
fi
SHELL_PID=$!

sleep 2
if command -v "$CTL_BIN" >/dev/null; then
    if "$CTL_BIN" ping >>"$LOG" 2>&1; then
        echo "==> glyphctl ping: ok"
    else
        echo "warning: glyphctl ping failed (see $LOG)" >&2
    fi
fi

if [ "$KEEP" = "1" ]; then
    echo "==> session is live. Press Ctrl-C to stop."
    echo "    WAYLAND_DISPLAY=$WAYLAND_DISPLAY XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR"
    echo "    $CTL_BIN command"
    wait "$SHELL_PID"
    exit 0
fi

sleep 2
if command -v grim >/dev/null; then
    grim "$ROOT/glyphos.png" >>"$LOG" 2>&1 || true
fi

echo "==> smoke test complete"
