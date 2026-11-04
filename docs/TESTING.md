# Safe isolated testing

GlyphOS is a **layer-shell desktop**. If you run it on your real session it will
attach a panel, dock and overlays to the desktop you are using. For development
that is sometimes acceptable; for first runs and regressions it is not. Use a
nested compositor in a disposable environment instead.

The harness lives at `scripts/nested/run-nested.sh`.

---

## 1. What the harness isolates

| Resource | Redirected to |
|---|---|
| `HOME` | `$TMP/glyphos-nested.*/home` |
| `XDG_CONFIG_HOME` | `$TMP/.../config` |
| `XDG_DATA_HOME` | `$TMP/.../data` |
| `XDG_CACHE_HOME` | `$TMP/.../cache` |
| `XDG_STATE_HOME` | `$TMP/.../state` |
| `XDG_RUNTIME_DIR` | `$TMP/.../runtime` (mode 0700) |
| D-Bus session | private `dbus-run-session` |
| Compositor | child process, killed by trap |

The host compositor, notification daemon, font cache and user config are not
modified. The shell still finds `assets/` because `Paths::discover` uses the
compile-time repository path in a dev build.

Dependencies: `labwc` (preferred) or `sway`, plus `grim` for screenshots and
`wayland-utils` for protocol verification. `xorg-xephyr` is only needed for
X11 mode.

---

## 2. Headless mode (default, safest)

No display server, no input, no host interaction. Great for CI, smoke tests and
asset/UI screenshot review.

```sh
scripts/nested/run-nested.sh
```

What happens:

1. Builds `glyph-shell` and `glyphctl`.
2. Starts `labwc` (or `sway`) with `WLR_BACKENDS=headless`,
   `WLR_HEADLESS_OUTPUTS=1`, `WLR_RENDERER=pixman`.
3. Waits for `wayland-1`, verifies `zwlr_layer_shell_v1`.
4. Starts the shell under a private D-Bus session.
5. Runs `glyphctl ping`.
6. Waits for the first frame, captures `glyphos.png` with `grim`.
7. Kills the session on exit and prints the temp directory.

Inspect the result:

```sh
# path is printed at the end
xdg-open /tmp/glyphos-nested.xxxx/glyphos.png
cat /tmp/glyphos-nested.xxxx/nested.log
```

Use `KEEP=1` to leave it running for a short manual inspection (headless has no
pointer, but you can still drive IPC):

```sh
KEEP=1 scripts/nested/run-nested.sh
# in another terminal, using the values printed by the script:
XDG_RUNTIME_DIR=/tmp/glyphos-nested.xxx/runtime \
HOME=/tmp/glyphos-nested.xxx/home \
target/debug/glyphctl command
target/debug/glyphctl reload-theme
target/debug/glyphctl notif-send "Build" "headless smoke test"
```

---

## 3. X11 mode (interactive, isolated window)

Use this when you need to click and type inside the test desktop. Xephyr gives
you a real X window on your host; labwc/sway runs inside it with the X11
backend.

```sh
sudo pacman -S --needed xorg-xephyr labwc grim
scripts/nested/run-nested.sh x11
```

- Xephyr picks a free display (`:99`, `:100`, …) and runs at 1600×900.
- `WLR_BACKENDS=x11` + `WLR_RENDERER=pixman` keeps rendering software-only.
- All GlyphOS state is in the temp tree.
- Close the Xephyr window or press Ctrl-C in the script to tear down.

Manual QA in this mode:

1. Panel appears on the configured edge.
2. Click the app-grid mark (left) → Glyph Command opens and focuses.
3. Type an app name → instant results. Enter launches.
4. Type `workspace 2` → workspace result.
5. Click the clock → quick flyout; Esc closes.
6. Click a stat indicator → Control Center.
7. Right-click desktop? (overlay dismissal is a plain left-click on desktop).
8. Drag/resize a window; the dock/panel must stay anchored.
9. Press XF86 volume/brightness keys if your host forwards them (optional).

---

## 4. Nested Wayland mode (inside the current session)

This runs a second wlroots compositor as a Wayland client of your current
compositor. It is convenient on a Hyprland/Sway host, but it is the least
isolated mode because the nested compositor must use the host Wayland socket.

```sh
scripts/nested/run-nested.sh wayland
```

This mode is **experimental**: the harness detects the new socket created in
the host runtime directory and bridges it into the private runtime directory.
If your compositor refuses nested mode, use the headless or X11 path.

> Do **not** use `scripts/dev-run.sh` as a safety test. It attaches to the real
> session by design.

---

## 5. Test the visual system live

With a running nested session, edit `$ROOT/config/glyphos/glyphos.toml` (the
path is under the temp `XDG_CONFIG_HOME`) and call:

```sh
glyphctl reload-theme
```

Checklist:

| Change | Expected live result |
|---|---|
| `theme.accent = "#D71921"` | selection borders, clock seconds, critical meter dots |
| `theme.glass = "opaque"` | no blur, solid surfaces, highest contrast |
| `theme.appearance = "light"` | Crystal White palette, black icon variant (app assets) |
| `theme.animation_intensity = 0` | popovers appear without translation |
| `panel.position = "bottom"` | panel, command, quick flyout and dock re-anchor |
| `widgets.position = "bottom-left"` | widget stack moves to the other corner |
| `widgets.clock = false` | clock card disappears, system card remains |
| `widgets.enabled = false` | widget layer hides |

Restart required: `panel.show_*`, `panel.compact`, dock pins/geometry.

---

## 6. Smoke-test commands

```sh
# assets only (no display, no Rust)
scripts/gen-assets.sh --check
python3 -m unittest tools.glyph_assets.test_generator

# headless core/system logic
cargo test -p glyph-core -p glyph-system

# compile everything (needs GTK + layer-shell)
scripts/check.sh
```

Nested smoke test (inside the private session):

```sh
glyphctl ping
glyphctl command
glyphctl quick
glyphctl control
glyphctl notif-send "GlyphOS" "notification path"
glyphctl reload-theme
```

---

## 7. CI recipe

Headless mode is designed for a machine with no display:

```sh
# minimal CI image needs: rust, gtk4, gtk4-layer-shell, pkgconf, python3,
# labwc, grim, wayland-utils, dbus
scripts/check.sh
scripts/nested/run-nested.sh
test -s /tmp/glyphos-nested.*/glyphos.png
```

If `labwc` is unavailable in the image, install `sway` and set
`COMPOSITOR=sway`.

---

## 8. Troubleshooting

| Symptom | Diagnosis | Fix |
|---|---|---|
| `install labwc (preferred) or sway` | no wlroots compositor | install one; verify `wayland-info \| grep zwlr_layer_shell_v1` |
| `timed out waiting for wayland-1` | compositor failed to start | read `$ROOT/nested.log`; try `COMPOSITOR=sway` |
| `compositor does not advertise wlr-layer-shell` | wrong compositor | use labwc/sway/Hyprland, not Weston |
| `grim` produces no file | headless output not ready | increase the wait after shell start; check `wayland-info` output |
| shell exits immediately | missing native libs | run `ldd target/debug/glyph-shell`; source `scripts/lib/env.sh` |
| notification test fails | private D-Bus session | use `glyphctl notif-send`, which goes through the shell IPC path |
| fonts look like a generic sans | first-run font cache | restart shell once inside the nested HOME |
| `wayland` mode cannot find a socket | host compositor refuses nested | use `headless` or `x11` |

---

## 9. Manual visual QA (release gate)

- [ ] Panel at top and bottom; dock clears a bottom panel.
- [ ] Doto digits crisp at 100% and 125% scale.
- [ ] No pure-white glow on black; mid-gray depth only on cards.
- [ ] Red appears only on selection/alert/critical meter/brand tile.
- [ ] Command bar dot grid is subtle, never competes with text.
- [ ] Selected launcher row has a 1 px red inset border.
- [ ] Widget dot meters match real CPU/memory within one tick.
- [ ] Widget stack does not overlap the panel in any corner.
- [ ] OSD/quick flyout enter animation respects reduced motion.
- [ ] Notification banner/history close round-trip.
- [ ] Light theme is readable and icons switch to the black variant.
- [ ] Keyboard-only: Super+Space, ↑/↓, Enter, Esc.
