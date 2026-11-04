# Asset system

All icons, brand marks, dot-matrix specimens and grid wallpapers are generated
from code. The generator uses only the Python standard library, so assets can
be rebuilt in a bare checkout and verified in CI.

```sh
scripts/gen-assets.sh            # write changed files
scripts/gen-assets.sh --check    # fail if committed assets are stale
python3 -m unittest tools.glyph_assets.test_generator
```

The canonical palette constants live in `tools/glyph_assets/palette.py` and are
tested against `crates/glyph-core/src/tokens.rs`.

---

## 1. Output tree

```
assets/
  icons/
    manifest.json               machine-readable name → path map
    preview.svg                 contact sheet: white / black / accent bands
    ui/
      white/*.svg               24×24, #FFFFFF primary
      black/*.svg               24×24, #101010 primary
      accent/*.svg              24×24, #D71921 primary
    branding/
      glyph-mark.svg            4-tile mark on AMOLED black
      glyph-mark-transparent.svg
      glyph-wordmark.svg        mark + dot-matrix GLYPHOS + tagline
      glyph-dotmatrix.svg       5×7 type specimen
  wallpapers/
    glyphos-grid-dark.svg       1920×1080 dot field + mark + accent registration
    glyphos-grid-light.svg
```

`assets/icons/manifest.json` is designed for first-party apps:

```json
{
  "icons": {
    "wifi": {
      "white": "icons/ui/white/wifi.svg",
      "black": "icons/ui/black/wifi.svg",
      "accent": "icons/ui/accent/wifi.svg"
    }
  },
  "branding": {
    "mark": "icons/branding/glyph-mark.svg",
    "wordmark": "icons/branding/glyph-wordmark.svg"
  }
}
```

Apps choose the variant that matches their background, not the theme name.

---

## 2. Icon catalog

Required by the product brief:

| Name | Use |
|---|---|
| `launcher` | app-grid trigger; one red tile |
| `wifi` | connected network |
| `battery` | battery level |
| `volume` | audio output |
| `settings` | settings/sliders |
| `trash` | delete/empty |

Extended:

`wifi-off`, `battery-charging`, `volume-muted`, `bluetooth`, `brightness`,
`notifications`, `search`, `power`, `close`, `chevron-down`, `chevron-up`,
`chevron-right`, `terminal`, `files`, `monitor`, `store`, `check`, `grid`.

### Geometry contract

- 24×24 viewBox.
- 1.6 px stroke; square caps; miter joins.
- No gradients, filters, embedded raster or external references.
- `currentColor` is set on the root `color` attribute.
- At most one accent element per icon.
- Legible at 16 px; tested at 24/48/96 px in the preview sheet.

### GTK usage

```rust
// dark theme
let path = paths.assets_dir.join("icons/ui/white/wifi.svg");
let image = gtk::Image::from_file(path);
image.set_pixel_size(16);
```

For a symbolic icon theme, copy a variant into
`~/.local/share/icons/hicolor/scalable/status/` and load by name.

---

## 3. Dot-matrix renderer

`tools/glyph_assets/dotfont.py` contains a 5×7 uppercase font and emits each
set pixel as a small rounded square. It is used for:

- the `glyph-wordmark.svg` brand lockup;
- the type specimen (`glyph-dotmatrix.svg`);
- wallpaper wordmarks;
- preview-sheet labels.

The live shell uses a real font file (Doto by default, optional licensed NDot
via `theme.display_font`). The renderer guarantees brand artwork is reproducible
without font packages.

```python
from tools.glyph_assets.dotfont import render_text_svg
open("hello.svg", "w").write(render_text_svg("GLYPHOS", dot=8, color="#FFFFFF"))
```

---

## 4. Adding an icon

1. Open `tools/glyph_assets/icons.py`.
2. Add geometry to `_BODIES` using the 24×24 grid. Use `_strokes(...)` for line
   art and `currentColor` for fill.
3. Use `ACCENT` only for the single alert/active element.
4. Run `scripts/gen-assets.sh`.
5. Commit `assets/icons/ui/{white,black,accent}/<name>.svg`, the updated
   `preview.svg` and `manifest.json`.
6. Run `scripts/gen-assets.sh --check` and the Python tests.

The preview sheet and manifest update automatically because both iterate
`ICON_NAMES`.

---

## 5. Wallpapers

The generated grid wallpapers are 1920×1080 SVG:

- AMOLED black or Crystal White base;
- 28 px dot field at 10% opacity;
- 8 px dot-matrix `GLYPHOS` lockup;
- one red registration rule;
- lower-right 4-tile mark.

They are safe defaults; users can set `wallpaper` in `glyphos.toml` to any
absolute path. GTK loads SVG through its image loaders (librsvg on most
distros) or PNG/JPG without extra work.
