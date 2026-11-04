# GlyphOS — Architecture & Design Blueprint

> **Every detail. By design.**  
> A Nothing OS-inspired Linux desktop: OLED black, pure white, one red accent,
> dot-matrix identity, frosted glass, and widgets built from real system state.

This document is the system map for the code in this repository. It explains
what each layer owns, how the visual language is encoded, how assets are
generated, and how to run the result without touching the host desktop.

The short version:

```
Wayland compositor (glyphwm, later)  ←→  glyph-shell (GTK4 layer surfaces)
                                             │
                       glyph-core (tokens, config, IPC, asset paths)
                       glyph-system (NetworkManager, BlueZ, PipeWire, /proc)
```

Status is marked honestly: **implemented**, **partial**, **planned**.

---

## 1. Product thesis

GlyphOS is not a wallpaper pack or a CSS reskin. It is a real shell process on
top of a real Wayland session, with a strict design system and honest data
adapters. Three rules govern every feature:

1. **Truth over decoration.** Wi-Fi, battery, audio, brightness, CPU, memory
   and windows come from real sources. Missing hardware produces a reason
   string, not a fake value.
2. **One accent, one voice.** Saturated red (`#D71921`) is an event color:
   selection, alert, recording, critical battery. It is never body text.
3. **Tokens, not hardcoded pixels.** Every surface is rendered from
   `glyph-core::tokens`. A config edit changes the whole shell at once.

---

## 2. Architecture

### 2.1 Layered view

```
┌──────────────────────────────────────────────────────────────────────┐
│ Presentation                                                         │
│  glyph-shell (one GTK4 process)                                      │
│   panel · dock · Glyph Command launcher · Control Center             │
│   notification strip · OSD · quick flyout · floating widget engine   │
├──────────────────────────────────────────────────────────────────────┤
│ Domain / design                                                      │
│  glyph-core                                                          │
│   design tokens → generated CSS · glyphos.toml · IPC protocol        │
│   asset path resolver · product identity                             │
├──────────────────────────────────────────────────────────────────────┤
│ System adapters                                                      │
│  glyph-system                                                        │
│   NetworkManager (nmcli) · BlueZ (bluetoothctl) · PipeWire (wpctl)   │
│   backlight sysfs · battery power_supply · /proc CPU + memory        │
├──────────────────────────────────────────────────────────────────────┤
│ Session / compositor seam                                            │
│  compositor adapter: hyprland IPC (dev fallback) | glyphwm (planned) │
│  wlr-layer-shell · Wayland · kernel KMS/DRM                           │
└──────────────────────────────────────────────────────────────────────┘
```

### 2.2 Process model

- **One shell process**, many layer surfaces. The desktop, panel, dock,
  launcher, control center, notification strip, OSD, quick flyout and widget
  stack are independent `gtk::Window` layer surfaces.
- **One background poller** per slow source. UI callbacks read cached snapshots
  (`snap_cache`, `ws_cache`, `window_cache`); the GTK main thread never blocks
  on a subprocess or sysfs read.
- **IPC server**: Unix socket at `$XDG_RUNTIME_DIR/glyphos/shell.sock`, mode
  0600, JSON lines. `glyphctl` is the reference client; keybinds use the same
  channel.
- **Failure policy**: a crashed widget or overlay does not take down the
  compositor; the shell restarts cheaply. Partial hardware shows an explicit
  unavailable state.

### 2.3 Compositor seam

`crates/glyph-shell/src/compositor.rs` is the only file that knows which
compositor is in charge. The shell consumes a narrow interface: workspaces,
windows, focus, close, workspace switch. The development fallback is Hyprland;
`glyphwm` (Smithay) will implement the same interface. No component pretends
the fallback is GlyphOS-branded compositor code.

### 2.4 Layout pass

`crates/glyph-shell/src/ui/layout.rs` is the single owner of layer-surface
anchors. Surfaces register once; `layout::apply(&config)` runs at startup and
after `glyphctl reload-theme`. This is what makes panel position and widget
corner live-reloadable:

| Surface | Anchor source |
|---|---|
| panel | `[panel] position`, `margin` |
| dock | bottom edge; lifts above a bottom panel |
| command | panel edge + 22 px offset |
| quick flyout | panel edge + 58 px offset |
| widgets | `[widgets] position`, `margin`, panel clearance |

---

## 3. Visual system

### 3.1 Palette

The dark palette is absolute-black OLED first. Mid-grays exist only to create
depth between surfaces.

| Token | Hex | Use |
|---|---|---|
| `bg_root` | `#000000` | desktop canvas, wallpaper base, OLED cutout |
| `surface` | `#000000` | primary window / shell base |
| `surface_elevated` | `#121212` | raised cards, inner panels |
| `surface_raised` | `#1F1F1F` | pressed states, nested cards |
| `ink` | `#FFFFFF` | primary text, active icons, meter fill |
| `ink_dim` | `#ADADAD` | secondary text, inactive labels |
| `accent` | `#D71921` | selection, alert, critical meter, brand tile |
| separator | white @ 8% | hairlines and dot grids |
| glass border | white @ 10% | one-pixel glass edge |

The light palette (`Crystal White`) is a near-white `#FAFAF8` canvas with
`#101010` ink. It shares the same red accent. Auto mode follows a 07:00–20:00
daylight curve.

**Contrast policy**

- White on black: 21:1.
- `#ADADAD` on black: ≈ 9:1.
- Red on black: ≈ 4.1:1, so red is used for large marks, one-pixel borders,
  meter segments and state changes — **not** for small body copy.
- Red on white: ≈ 5.2:1, safe for labels in the light theme.
- `GlassLevel::Opaque` is the accessibility mode: zero blur, no alpha
  background dim, highest contrast.

### 3.2 Typography

Three roles, one stack:

| Role | Default | Fallback | Usage |
|---|---|---|---|
| Display / dot matrix | user-supplied NDot path | bundled **Doto** (OFL) | clock, workspace dots, brand, big numerals |
| UI text | Inter | system sans | labels, body, settings |
| Technical / mono | Space Mono | system mono | percentages, paths, dot-meter values |

- `theme.display_font` accepts a licensed NDot file. NDot is Nothing's
  proprietary face; it is **not** redistributed here. Doto is the shipped OFL
  fallback.
- The asset generator contains a 5×7 dot-matrix renderer
  (`tools/glyph_assets/dotfont.py`) used for reproducible brand marks,
  wallpapers and previews. It is not a replacement for the live text font; it
  is the guarantee that identity artwork renders identically on any machine.
- Sizes: 11/13/18/28/44/56/96 px (`.ndot-xs` … `.ndot-clock`), 14 px body,
  12 px small, 13 px mono.

### 3.3 Grid, geometry, glass

- **Spacing**: 4 px base; 8/12/16/24 for components; 38–44 px panel.
- **Radius**: pills 999 px; panel/dock 14 px; command bar 6 px; widget cards
  **2 px**; 1 px hairlines. The mix of capsule controls and hard rectangles is
  deliberate: soft interaction, sharp information.
- **Dot grid**: a 10–12 px radial dot field at 8–35% opacity, used behind the
  desktop mark and the launcher canvas. It is a texture, never a busy
  background.
- **Glass recipe**:

  | Level | Blur | Tint | Use |
  |---|---|---|---|
  | Frosted | compositor blur, sigma from `blur_quality` | `glass_opacity` (default 82%) | default |
  | Reduced | none | 94% | weak GPU / battery |
  | Opaque | none | 100% | accessibility / cutout |

  Blur executes in the compositor; CSS owns the tint, border and fallback, so
  the shell degrades cleanly when blur is unavailable.

### 3.4 Motion

- One duration token: `animation_intensity` 0–100 → 90–220 ms.
- Entrances: `drop-in` for top-anchored popovers, `slide-up` for OSD.
- Hover/press only changes background, border or a 0.94 scale; no bouncing.
- `animation_intensity = 0` is the reduced-motion contract.

### 3.5 Iconography

- 24×24 grid, 1.6 px stroke, square caps, miter joins.
- Geometry-first: no gradients, no shadows, no multi-color illustrations.
- One red element maximum per icon (brand tile, charging bolt, mute slash).
- Three emitted variants: **white** (dark theme), **black** (light theme),
  **accent** (active/alert).
- Required set: launcher, Wi-Fi, battery, volume, settings, trash. Extended
  set: Wi-Fi off, charging, muted, Bluetooth, brightness, notifications,
  search, power, close, chevrons, terminal, files, monitor, store, check, grid.

---

## 4. Component blueprints

### 4.1 Panel

```
┌─────────────────────────────────────────────────────────────────────┐
│ [▦] │ • •• •  │        ●●:●●        │  ⬈ 84  ♪ 42  ᛒ  ⯀ 87%        │
└─────────────────────────────────────────────────────────────────────┘
   launcher   workspaces      dot clock           real system indicators
```

- Left: 2×2 app-grid mark (one red tile) opens Glyph Command; workspace pills
  come from the compositor adapter.
- Center: Doto clock; click opens the quick flyout (calendar, media,
  notification history).
- Right: real network/audio/Bluetooth/battery indicators; each opens Control
  Center.
- Config: `[panel] position = "top" | "bottom"`, `height`, `margin`,
  `show_workspaces`, `show_clock`, `show_stats`, `compact`.
- Live: position, margin, theme, glass, scale, accent. Composition switches
  apply on restart (documented limitation).

### 4.2 Glyph Command (launcher)

- Parses standard freedesktop `.desktop` entries from
  `/usr/share/applications` and `~/.local/share/applications`.
- Cached registry (`desktop_apps_cached`) makes search instant; every
  keystroke re-ranks apps, running windows and `workspace N` commands.
- Result list uses the dot-grid canvas, two-digit mono index, red-soft selected
  row and a 1 px red inset border. Keyboard: ↑/↓, Enter, Esc.
- Future: grid mode with 2D dot highlights, frequency ranking, recent apps.

### 4.3 Floating widget engine

A bottom layer-shell surface pinned to a corner (`[widgets] position`).
Bottom layers sit above the wallpaper but below application windows.

**Clock widget** — `HH:MM` in the display face, uppercase date, red seconds,
24-dot hour meter (past hours white, current hour red).

**System widget** — 14-segment dot meters for CPU and memory, load average,
battery from the shared snapshot. Data sources: `/proc/stat`,
`/proc/meminfo`, `/proc/loadavg`; no external process.

```
┌ SYSTEM · LIVE ─────────────┐
│ CPU  ■■■■■■■□□□□□□□   48%  │
│ MEM  ■■■■■■■■■■□□□□   71%  │
│ ─────────────────────────  │
│ LOAD 1.24          BAT 87% │
└────────────────────────────┘
```

- Meters light whole dots; the final lit dot turns red above 85%.
- `sysmon::Monitor` stores only the previous CPU counters; the sampler is
  stateful and cheap enough for a 1 s main-thread tick.
- Config: `enabled`, `position` (`top-left|top-right|bottom-left|bottom-right`),
  `margin`, `width`, `clock`, `system`.

### 4.4 Notification center / OSD / quick flyout

These already exist in the shell:

- Real `org.freedesktop.Notifications` daemon on the session bus, with
  user-close round-trip.
- Notification history in the quick flyout.
- OSD bubble above the dock for XF86 volume/brightness keys, backed by real
  adapter changes.

---

## 5. Asset generation system

The generator is standard-library Python, deterministic, and safe to run
before Rust is installed.

```
tools/glyph_assets/
  palette.py      exact hex constants (mirrors glyph-core tokens)
  dotfont.py      5×7 font + SVG renderer
  icons.py        24×24 icon geometry + variants
  generate.py     CLI, manifest, wallpaper/preview composition, --check
  test_generator.py  stdlib unittest suite
        │
        ▼
assets/
  icons/ui/{white,black,accent}/*.svg
  icons/branding/glyph-mark.svg · glyph-wordmark.svg · glyph-dotmatrix.svg
  icons/preview.svg · icons/manifest.json
  wallpapers/glyphos-grid-dark.svg · glyphos-grid-light.svg
```

Commands:

```sh
scripts/gen-assets.sh            # regenerate changed assets
scripts/gen-assets.sh --check    # fail on stale/missing/malformed assets
python3 -m unittest tools.glyph_assets.test_generator
```

Rules for adding an icon:

1. Add geometry to `_BODIES` in `tools/glyph_assets/icons.py` on a 24×24 grid.
2. Use `currentColor` for the primary stroke/fill; use `ACCENT` only for the
   single alert element.
3. Run `scripts/gen-assets.sh`; commit all three variants.
4. Add a smoke row to `assets/icons/preview.svg` automatically (it iterates
   `ICON_NAMES`).
5. `--check` in CI prevents hand-edited SVGs from drifting.

The manifest is the stable contract for app developers:

```json
{
  "icons": {
    "battery": {
      "white": "icons/ui/white/battery.svg",
      "black": "icons/ui/black/battery.svg",
      "accent": "icons/ui/accent/battery.svg"
    }
  }
}
```

---

## 6. Configuration & live reload

Config lives at `~/.config/glyphos/glyphos.toml`; see
[CONFIGURATION.md](CONFIGURATION.md) for the full schema.

```toml
[theme]
appearance = "dark"
accent = "#D71921"
glass = "frosted"

[panel]
position = "top"      # top | bottom
height = 40
margin = 0
show_workspaces = true
show_clock = true
show_stats = true

[widgets]
enabled = true
position = "top-right"  # top-left | top-right | bottom-left | bottom-right
margin = 24
width = 292
clock = true
system = true
```

`glyphctl reload-theme` re-reads the file, regenerates CSS, re-anchors every
registered surface and rebuilds the widget stack. No restart for:

- appearance, accent, glass level, glass opacity, scale, corner radius,
  animation intensity, fonts;
- panel edge/margin;
- widget corner/margin/width and clock/system toggles.

Restart required for:

- panel composition switches (`show_*`, `compact`);
- dock pins/position (next dock refresh picks up pins; geometry on restart);
- a new first-run font that fontconfig has not cached yet.

---

## 7. Safe isolated testing

Never test a new panel on your real session first. The shell uses layer-shell
and will attach to your actual desktop.

```sh
scripts/nested/run-nested.sh              # headless wlroots + screenshot
scripts/nested/run-nested.sh x11          # Xephyr + X11 backend
scripts/nested/run-nested.sh wayland      # nested inside current session
KEEP=1 scripts/nested/run-nested.sh       # manual QA, leave running
```

Isolation guarantees:

- `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME`,
  `XDG_STATE_HOME`, `XDG_RUNTIME_DIR` point into a fresh temp tree.
- D-Bus is a private `dbus-run-session`; the host notification daemon is not
  displaced.
- Fonts are installed into the temp HOME.
- Compositor child is killed on exit; the host compositor is untouched.
- `headless` needs no display at all and captures `glyphos.png` with `grim`.

Full dependency list, manual QA checklist and troubleshooting:
[TESTING.md](TESTING.md).

---

## 8. Build & dependencies

Minimum for the shell:

- Rust stable, Cargo
- GTK 4.16+, GLib, gdk-pixbuf, graphene, pango
- `gtk4-layer-shell` (1.x) + pkg-config
- a wlroots compositor with `wlr-layer-shell` (Hyprland, labwc, sway)
- Wayland session; `dbus-run-session`, `grim` for nested tests

```sh
scripts/build.sh             # assets + cargo build
scripts/check.sh             # assets, unit tests, workspace compile
scripts/check.sh --full      # + full workspace tests
scripts/dev-run.sh           # run on the current session (developer only)
```

Distro-specific package names and the local `gtk4-layer-shell` bootstrap are
in [BUILD.md](BUILD.md).

---

## 9. Repository map

```
crates/
  glyph-core/     tokens → CSS, config schema, IPC, paths, product identity
  glyph-system/   real adapters + /proc sysmon
  glyph-shell/    panel, dock, launcher, control, notify, OSD, widgets
  glyphctl/       CLI client for the IPC bus
compositor/
  glyphwm/        Smithay compositor (phase 3; not yet a running session)
assets/
  fonts/          Doto + Space Mono (OFL)
  icons/          generated SVG library (3 variants)
  wallpapers/     generated grid wallpapers + bundled PNG
tools/
  glyph_assets/   deterministic asset generator + tests
scripts/
  build.sh check.sh gen-assets.sh dev-run.sh
  nested/run-nested.sh
docs/
  BLUEPRINT.md ARCHITECTURE.md CONFIGURATION.md TESTING.md BUILD.md
```

---

## 10. Performance & failure budgets

- Panel tick: 1 s. System snapshot: 700 ms. Workspace cache: 700 ms. Widget
  monitors: 1 s. Launcher search: synchronous over an in-memory cache.
- No subprocess calls on the GTK main thread. No unbounded widget redraws:
  rebuilt cards drop their old weak references and their timers stop.
- Glass `Reduced`/`Opaque` are always available if the compositor has no blur.
- If `/proc` is unavailable, widgets show `--`; they never synthesize load.
- If `gtk4-layer-shell` is missing, the shell refuses to start rather than
  falling back to an undecorated window that would misrepresent the session.

---

## 11. Roadmap

| Phase | Scope | Status |
|---|---|---|
| 1 | workspace, tokens, config, IPC, fonts, dev scripts | implemented |
| 2 | shell surfaces, launcher, control center, workspaces | implemented |
| 3 | glyphwm Smithay compositor, tiling, window rules | partial (policy tests only) |
| 4 | glass engine, wallpaper ownership, motion | implemented, light QA pending |
| 5 | notifications, OSD, lock placeholder, screenshot | partial |
| 6 | first-party apps (files, terminal, settings, store, monitor) | planned |
| 7 | archiso, installer, first-boot | planned |
| 8 | accessibility, multi-monitor, crash hardening | ongoing |

New in this blueprint: generated icon system, 5×7 dot renderer, floating
widget engine with dot meters, configurable panel edge, live layout pass,
cached launcher registry, nested headless test harness.

---

## 12. Honesty markers

- `glyphwm` is a policy prototype, not a running compositor. The session runs
  on Hyprland today.
- NDot is proprietary; GlyphOS ships Doto and supports a user-supplied path.
- The widget engine reads `/proc`; containers with restricted `/proc` will
  show unavailable values.
- The light theme tokens exist and are generated, but a full photographic QA
  pass is still pending.
- Panel composition toggles and dock geometry require a restart; position,
  theme and widget corner are live.
