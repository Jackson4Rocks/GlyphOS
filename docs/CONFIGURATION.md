# Configuration — `~/.config/glyphos/glyphos.toml`

Created automatically with defaults on first launch of `glyph-shell`.
Every value below is honored live (live-appearance values reload the
stylesheet without restarting the shell).

```toml
[theme]
appearance = "dark"            # dark | light | auto
accent    = "#D71921"          # GlyphOS red; used sparingly by design
glass     = "frosted"          # frosted | reduced (no blur) | opaque (a11y)
glass_opacity = 82             # 0..100, surface tint strength
blur_quality  = 70             # 0..100 (compositor-dependent)
scale_percent = 100
animation_intensity = 80       # 0..100; 0 = reduced motion
corner_radius = 14
# User-supplied licensed NDot font path (from Nothing-adjacent licensing);
# when absent the OS falls back to Doto (OFL):
# display_font = "/home/me/.fonts/NDot-55-New.ttf"
ui_font   = "Inter"
mono_font = "Space Mono"

[panel]
position = "top"               # top | bottom
height = 40                    # total bar height in logical px
margin = 0                     # gap from the screen edge
show_workspaces = true
show_clock = true
show_stats = true
compact = false                # hides the workspace row

[widgets]
enabled = true
position = "top-right"         # top-left | top-right | bottom-left | bottom-right
margin = 24                    # inset from edge and panel
width = 292                    # card stack width
clock = true                   # dot-matrix clock card
system = true                  # CPU/memory/battery dot meters

[dock]
pinned = ["glyphos-terminal", "glyphos-files", "glyphos-settings"]
position = "bottom"            # bottom | left | right
icon_size = 44
autohide = false

[apps]
# Optional custom entries surfaced in Glyph Command and the dock.
# { name = "Obsidian", exec = "obsidian --no-sandbox %F", description = "Notes", icon = "obsidian" }

# wallpaper = "/path/to/wall.png"   # honored by glyphwm once it owns the desktop
```

Notes
- `pinned` dock entries resolve through the desktop-entry registry
  (`/usr/share/applications`, `~/.local/share/applications`) before falling
  back to raw exec.
- All colors are hex strings; alpha form `#RRGGBBAA` is accepted.
- The config file is written atomically by Settings surfaces; hand edits
  while the shell runs are picked up on `glyphctl reload-theme`.
- Widget data is real: `/proc/stat`, `/proc/meminfo`, `/proc/loadavg` and the
  battery adapter. A restricted `/proc` shows `--`, never a synthetic value.

## Live reload matrix

`glyphctl reload-theme` re-reads this file, regenerates the stylesheet,
re-anchors layer surfaces and rebuilds the widget stack.

| Setting | Live | Restart |
|---|---|---|
| `theme.appearance`, `accent`, `glass`, `glass_opacity`, `blur_quality` | ✅ | |
| `theme.scale_percent`, `corner_radius`, `animation_intensity`, fonts | ✅ | |
| `panel.position`, `panel.margin` | ✅ | |
| `panel.height` | ✅ (on next surface relayout) | |
| `panel.show_workspaces`, `show_clock`, `show_stats`, `compact` | | ✅ |
| `widgets.enabled`, `position`, `margin`, `width`, `clock`, `system` | ✅ | |
| `dock.pinned` | ✅ (2 s refresh) | |
| `dock.position`, `dock.icon_size`, `dock.autohide` | | ✅ |
| `wallpaper` | | ✅ (desktop layer rebuild) |

If the panel moves to the bottom edge, the dock lifts clear of it, and the
command bar/quick flyout anchor above the bar instead of below it.
