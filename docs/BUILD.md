# Build & dependencies

GlyphOS currently targets **Arch Linux + Wayland** but the Rust/GTK code is
portable to any distro with GTK 4.16+ and wlr-layer-shell.

## 1. Dependency matrix

| Dependency | Why | Arch package |
|---|---|---|
| Rust stable + Cargo | workspace build | `rustup` / `rust` |
| GTK 4.16+ | shell surfaces | `gtk4` |
| GLib / Pango / Graphene / gdk-pixbuf | GTK runtime | `glib2 pango graphene gdk-pixbuf2` |
| gtk4-layer-shell 1.x | panel/dock/overlay layer surfaces | `gtk4-layer-shell` |
| pkg-config | native build discovery | `pkgconf` |
| Wayland + wlroots compositor | session with `wlr-layer-shell` | `hyprland` / `labwc` / `sway` |
| DBus session | notification daemon/IPC | `dbus` |
| Python 3 (stdlib only) | asset generator + tests | `python` |
| grim + wayland-utils | nested screenshot/protocol check | `grim wayland-utils` |
| Xephyr (optional) | X11 nested test mode | `xorg-xephyr` |

### Arch Linux

```sh
sudo pacman -S --needed base-devel rust gtk4 gtk4-layer-shell pkgconf \
    glib2 pango graphene gdk-pixbuf2 wayland wayland-protocols \
    dbus python grim wayland-utils labwc
# optional nested X11 mode:
sudo pacman -S --needed xorg-xephyr
```

### Debian / Ubuntu (24.04+)

```sh
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-4-dev \
    libgtk4-layer-shell-dev libglib2.0-dev libpango1.0-dev \
    libgraphene-1.0-dev libgdk-pixbuf-2.0-dev libwayland-dev \
    wayland-protocols dbus python3 grim wayland-utils labwc
# optional:
sudo apt install -y xserver-xephyr
```

If your distro does not package `gtk4-layer-shell` (or ships a version below
1.0), use the local bootstrap:

```sh
scripts/setup-gtk4-layer-shell.sh
export PKG_CONFIG_PATH="$HOME/.local/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
export LD_LIBRARY_PATH="$HOME/.local/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

`scripts/lib/env.sh` prepends `~/.local` automatically for every build script.

### Fedora

```sh
sudo dnf install -y gcc gcc-c++ make pkgconf-pkg-config rust cargo \
    gtk4-devel gtk4-layer-shell-devel glib2-devel pango-devel \
    graphene-devel gdk-pixbuf2-devel wayland-devel wayland-protocols-devel \
    dbus-daemon python3 grim wayland-utils labwc
```

## 2. Build

```sh
git clone <repo> GlyphOS
cd GlyphOS
scripts/gen-assets.sh          # optional if assets are already committed
scripts/build.sh               # debug workspace build
scripts/build.sh --release     # release workspace build
```

The first Rust build compiles GTK bindings and takes a few minutes. Subsequent
builds are incremental.

### Verify

```sh
scripts/check.sh               # assets + core/system unit tests + compile
scripts/check.sh --full        # + full workspace tests
```

`glyph-core` and `glyph-system` are headless and testable without a display.
`glyph-shell` requires the native GTK/layer-shell libraries at compile time.

## 3. Run

On a real session (developer machine only):

```sh
scripts/dev-run.sh
glyphctl ping
glyphctl command
glyphctl reload-theme
```

**Do not use `dev-run.sh` as your first test.** It attaches layer surfaces to
the real session. Use the nested harness in [TESTING.md](TESTING.md).

## 4. Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `gtk4-layer-shell-0 not found` | pkg-config cannot see the library | install distro package or run `setup-gtk4-layer-shell.sh` + `source scripts/lib/env.sh` |
| `undefined reference to gtk_...` | GTK 4 too old | upgrade to 4.16+ |
| panel does not appear | compositor lacks `wlr-layer-shell` | use Hyprland/labwc/sway; verify with `wayland-info \| grep layer_shell` |
| `glyph-shell already running` | single-instance socket is live | `glyphctl ping`; remove stale `$XDG_RUNTIME_DIR/glyphos/shell.sock` after a crash |
| no fonts in nested run | first launch installs to temp HOME | expected; restart shell once after `fc-cache`, or install Doto system-wide |
| widgets show `--` | `/proc` restricted | run outside a hardened container; this is honest unavailability |
| asset check fails | SVGs were hand-edited | `scripts/gen-assets.sh` then re-run `--check` |

## 5. Uninstall / clean

The shell writes only:

- `~/.config/glyphos/glyphos.toml`
- `~/.local/share/fonts/glyphos/` (bundled OFL fonts)
- `$XDG_RUNTIME_DIR/glyphos/shell.sock`
- `~/.local/state/glyphos/` via `directories`

Remove those directories to reset. Nested runs never touch them.
