# Architecture

## 1. Layered view

```
┌────────────────────────────────────────────────────────────────┐
│  GlyphOS Shell (crates/glyph-shell, GTK4 + gtk4-layer-shell)   │
│   panel · dock · Glyph Command · Control Center · notifications │
├────────────────────────────┬───────────────────────────────────┤
│ glyph-core (tokens, config │ glyph-system (real adapters:         │
│ protocol, IPC bus)         │ nmcli, BlueZ, PipeWire/wl-pulse,    │
│                            │ sysfs backlight + battery)          │
├────────────────────────────┴───────────────────────────────────┤
│ compositor adapter (compositor.rs)                              │
│   backend: "glyphwm" (planned) / "hyprland" (dev fallback)      │
├──────────────────────────────────────────────────────────────────┤
│ Wayland + wlr-layer-shell   │  kernel: KMS, DRM, backlight,    │
│                             │  power_supply, networkd stack    │
└──────────────────────────────────────────────────────────────────┘
```

### Compositor adapter — the honesty seam

`crates/glyph-shell/src/compositor.rs` is the *only* place that knows which
compositor is in charge. The shell works against a narrow surface:
workspaces, windows, focus, close. Two backends exist:

- **hyprland** — today's development fallback; a complete, running
  compositor. Real JSON IPC; never simulated.
- **glyphwm** — the custom Smithay compositor in `compositor/`. It will
  speak the same interface; until it exists as a working compositor, this
  file says so in plain terms.

The fallback is *documented, labeled as fallback*, and carries no branding:
that is the deliberate rule — modularity over disguise.

## 2. Design tokens (`glyph-core::tokens`)

One stylesheet function renders the *entire* shell CSS from tokens:

- `appearance`: dark / light / auto (auto resolves by time of day)
- `accent`: signature `#D71921` used sparingly
- `glass`: frosted / reduced / opaque (accessibility + weak-GPU fallback)
- `glass_opacity` (0..100), `blur_quality` (0..100)
- typography: display font (Dot matrix; user-supplied NDot supported via
  `display_font` path with fallback `Doto`), UI font `Inter`, mono
  `Space Mono`
- `corner_radius`, `animation_intensity` → generated `--anim` durations

Tokens → one CSS string → `install_css()` at startup plus live
`ReloadTheme` IPC (Control Center mode switch writes `glyphos.toml` and
hot-relaunches the stylesheet). No surface hardcodes colors.

### Glass materials

`GlassMaterial { blur_sigma, tint_opacity, border, background_dim }` —
large shells vs popovers get different defaults. Blur execution belongs to
the compositor backend (`hyprland` has blur; when `glyphwm` lands, its own
blur pipeline is wired). CSS `backdrop-filter` stays per-material so
`reduced` / `opaque` modes degrade gracefully by construction.

### Layout pass (`ui/layout.rs`)

Every layer surface registers once. `layout::apply(&Config)` runs at startup
and after `glyphctl reload-theme`, and is the single owner of:

- panel edge (`top` / `bottom`), margin and dock clearance;
- command bar / quick flyout offsets relative to the panel;
- floating-widget corner and panel avoidance.

This keeps `glyphos.toml` authoritative without restarting the shell. Panel
composition switches and dock geometry still require a restart (honest
limitation).

### Floating widget engine (`ui/widgets.rs`)

A bottom layer-shell surface pinned to `[widgets] position`, above the
wallpaper and below application windows. Two cards are implemented:

- **dot clock** — chrono local time, uppercase date, red seconds, 24-dot hour
  meter;
- **system monitor** — CPU delta from `/proc/stat`, memory from
  `/proc/meminfo`, load from `/proc/loadavg`, battery from the shared snapshot,
  rendered as 14-segment dot meters. The last lit dot turns red above 85%.

`glyph_system::sysmon::Monitor` owns the previous CPU counters; parsing is
unit-tested with synthetic `/proc` text. Widget rebuilds drop weak references
so old timers stop.

### Asset pipeline (`tools/glyph_assets/`)

Deterministic, stdlib-only Python generator for the 24×24 icon library in
white / black / accent variants, brand marks, a 5×7 dot-matrix specimen,
contact sheet, manifest and grid wallpapers. `scripts/gen-assets.sh`
regenerates; `--check` fails CI on stale or malformed assets. See
[ASSETS.md](ASSETS.md).

## 3. IPC bus

Unix socket `$XDG_RUNTIME_DIR/glyphos/shell.sock` (mode 0600), JSON-per-line.
`glyphctl` is the reference client; the same channel serves desktop
keybinds (e.g. Hyprland binds map to `glyphctl command` etc.).
Protocol: `{t:"command"|"control"|"notify"|"launch"|"workspace"|"reload-theme"|"notif-send"|"ping"}` →
`{t:"ok"}` / `{t:"err",message}` / `{t:"pong",version,uptime_secs}`.

## 4. Notification daemon (`glyph-shell::notify_bus`, phase 5)

A `glyph-notifd` thread inside glyph-shell serves
`org.freedesktop.Notifications` on the session bus (zbus 5 blocking API):

- `Notify` / `CloseNotification` / `GetCapabilities` (`["body"]`) /
  `GetServerInformation`; the well-known name is claimed with replace +
  allow-replacement (standard daemon takeover semantics; if an unwilling
  owner holds it, the reason is logged and nothing is faked).
- Events cross into GTK through the shell signal channel;
  the notify surface renders the latest entries and auto-hides.
- UI-side closes are echoed back through a dedicated bridge channel as the
  D-Bus `NotificationClosed(id, reason)` signal (spec reason codes).

## 3.1 Safe nested session

`scripts/nested/run-nested.sh` builds a disposable wlroots session with
redirected `HOME`/`XDG_*`, a private D-Bus bus and a child compositor. Modes:
`headless` (default, screenshots with `grim`), `x11` (Xephyr, interactive),
`wayland` (nested inside the current session, experimental). Nothing writes to
the host config, font cache or notification bus. See [TESTING.md](TESTING.md).

## 4. Process model & failure policy

- One shell process, several layer surfaces. If a *component* crashes the
  shell's restart is cheap (sub-second) and every surface re-registers on
  its own thread closures.
- Polling threads run at 500–700 ms into lock-guarded caches (`snap_cache`,
  `ws_cache`, `window_cache`); UI ticks read caches only — the GTK main
  thread never blocks on subprocesses or disk.
- System adapters return typed results; unavailable hardware surfaces an
  honest reason string ("no backlight device...") instead of hiding the UI.

## 6. Future phases (tracked in docs/ROADMAP.md)

- glyphwm (Smithay): floating + tiling, layer-shell, rootwm protocol.
- First-party applications (Files, Terminal, Settings, Store, Monitor…)
  consume `glyph-core` tokens and `glyph-system` adapters directly.
- dist/: archiso-based ISO, installer, polkit rules for backlight/store,
  greetd greeter integration.
