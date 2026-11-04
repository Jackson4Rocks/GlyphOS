"""Generate the complete GlyphOS SVG asset set deterministically.

Usage:
    python3 -m tools.glyph_assets.generate
    python3 -m tools.glyph_assets.generate --check
    python3 -m tools.glyph_assets.generate --out /tmp/glyph-assets

`--check` regenerates in memory and fails if any committed asset is missing,
stale or not well-formed XML. It is safe to run in CI with no display.
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

from .dotfont import render_text_group, render_text_svg, text_size
from .icons import ICON_NAMES, icon_body, render_icon
from .palette import ACCENT, DARK, LIGHT, PURE_WHITE, VARIANTS

REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_OUT = REPO_ROOT / "assets"


# ---------------------------------------------------------------- helpers
def _svg(width: int, height: int, body: str, label: str = "") -> str:
    aria = f' aria-label="{label}"' if label else ""
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" '
        f'height="{height}" viewBox="0 0 {width} {height}"{aria}>\n'
        f"{body}\n</svg>\n"
    )


def _icon_scaled(name: str, x: int, y: int, scale: float, color: str) -> str:
    return (
        f'<g color="{color}" transform="translate({x} {y}) scale({scale})">'
        f"{icon_body(name)}</g>"
    )


def _text_label(x: int, y: int, text: str, color: str, size: int = 8) -> str:
    return (
        f'<text x="{x}" y="{y}" font-family="monospace" font-size="{size}" '
        f'letter-spacing="1.5" fill="{color}">{text}</text>'
    )


def _dot_grid(w: int, h: int, color: str, step: int = 24, opacity: float = 0.14) -> str:
    return (
        f'<defs><pattern id="dots" width="{step}" height="{step}" '
        'patternUnits="userSpaceOnUse">'
        f'<circle cx="1.5" cy="1.5" r="1.2" fill="{color}" opacity="{opacity}"/>'
        "</pattern></defs>"
        f'<rect width="{w}" height="{h}" fill="url(#dots)"/>'
    )


# ---------------------------------------------------------------- branding
def _brand_mark(size: int = 256, background: str | None = DARK["bg_root"]) -> str:
    tile = size * 0.28
    pad = size * 0.14
    gap = size * 0.06
    radius = size * 0.035
    x2 = pad + tile + gap
    y2 = pad + tile + gap
    bg = (
        f'<rect width="{size}" height="{size}" fill="{background}"/>'
        if background
        else ""
    )
    body = (
        f"{bg}"
        f'<rect x="{pad}" y="{pad}" width="{tile}" height="{tile}" rx="{radius}" fill="{PURE_WHITE}"/>'
        f'<rect x="{x2}" y="{pad}" width="{tile}" height="{tile}" rx="{radius}" fill="{ACCENT}"/>'
        f'<rect x="{pad}" y="{y2}" width="{tile}" height="{tile}" rx="{radius}" '
        f'fill="none" stroke="{PURE_WHITE}" stroke-width="{max(2, size * 0.012)}"/>'
        f'<rect x="{x2}" y="{y2}" width="{tile}" height="{tile}" rx="{radius}" '
        f'fill="{PURE_WHITE}" opacity="0.42"/>'
    )
    return _svg(size, size, body, "GlyphOS mark")


def _wordmark() -> str:
    width, height = 1000, 180
    dot = 5
    word_w, word_h = text_size("GLYPHOS", dot)
    x = 190
    y = 54
    body = (
        f'<rect width="{width}" height="{height}" fill="{DARK["bg_root"]}"/>'
        f'{_brand_mark(120, background=None).split(">", 1)[1].rsplit("</svg>", 1)[0]}'
        f'{render_text_group("GLYPHOS", x, y, dot, PURE_WHITE)}'
        f'{render_text_group("EVERY DETAIL. BY DESIGN.", x, y + word_h + 24, 2, DARK["ink_dim"])}'
        f'<rect x="{x}" y="{y + word_h + 12}" width="{word_w}" height="2" fill="{ACCENT}"/>'
    )
    return _svg(width, height, body, "GlyphOS wordmark")


def _brand_mark_transparent() -> str:
    return _brand_mark(256, background=None)


def _dot_matrix_specimen() -> str:
    lines = ["GLYPHOS", "ABCDEFGHIJKLMNOPQRSTUVWXYZ", "0123456789 :.-/+?!"]
    dot = 4
    width = max(text_size(line, dot)[0] for line in lines) + 96
    line_h = text_size("A", dot)[1] + 28
    height = line_h * len(lines) + 96
    parts = [f'<rect width="{width}" height="{height}" fill="{DARK["bg_root"]}"/>']
    parts.append(render_text_group("GLYPHOS DOT MATRIX · 5×7", 48, 26, 2, DARK["ink_dim"]))
    for index, line in enumerate(lines):
        color = PURE_WHITE if index == 0 else DARK["ink_dim"]
        parts.append(render_text_group(line, 48, 72 + index * line_h, dot, color))
    return _svg(width, height, "".join(parts), "GlyphOS dot-matrix specimen")


# ---------------------------------------------------------------- wallpapers
def _wallpaper(palette: dict[str, str], label: str) -> str:
    w, h = 1920, 1080
    ink = palette["ink"]
    dim = palette["ink_dim"]
    parts = [
        f'<rect width="{w}" height="{h}" fill="{palette["bg_root"]}"/>',
        _dot_grid(w, h, ink, step=28, opacity=0.10),
        # horizon rule and quiet corner registration marks
        f'<line x1="96" y1="792" x2="1824" y2="792" stroke="{ink}" opacity="0.16"/>',
        f'<rect x="96" y="776" width="88" height="4" fill="{ACCENT}"/>',
        render_text_group("GLYPHOS", 96, 96, 8, ink),
        render_text_group("EVERY DETAIL. BY DESIGN.", 100, 196, 2, dim),
        f"{_brand_mark(260, background=None)}",
    ]
    # The mark above is emitted at 0,0; translate it to the lower-right.
    parts[-1] = (
        f'<g transform="translate({w - 96 - 260} {h - 96 - 260})">'
        f"{_brand_mark(260, background=None).split('>', 1)[1].rsplit('</svg>', 1)[0]}"
        "</g>"
    )
    # sparse red glyph dots
    for x, y in ((1450, 280), (1540, 280), (1630, 280), (1450, 370), (1630, 370)):
        parts.append(f'<rect x="{x}" y="{y}" width="10" height="10" fill="{ACCENT}"/>')
    return _svg(w, h, "".join(parts), label)


# ---------------------------------------------------------------- preview
def _preview_sheet() -> str:
    cols = 9
    cell = 116
    margin = 56
    band_h = 500
    width = margin * 2 + cols * cell
    height = band_h * 3
    bands = [
        (DARK["bg_root"], PURE_WHITE, "WHITE ON AMOLED"),
        (LIGHT["surface"], LIGHT["ink"], "INK ON CRYSTAL"),
        (DARK["surface_raised"], ACCENT, "ACCENT / ALERT"),
    ]
    parts = []
    for band, (bg, fg, title) in enumerate(bands):
        y0 = band * band_h
        parts.append(f'<rect y="{y0}" width="{width}" height="{band_h}" fill="{bg}"/>')
        if band == 0:
            parts.append(_dot_grid(width, band_h, fg, step=18, opacity=0.08))
        parts.append(render_text_group(title, margin, y0 + 34, 2, fg))
        for index, name in enumerate(ICON_NAMES):
            row, col = divmod(index, cols)
            x = margin + col * cell + 20
            y = y0 + 76 + row * cell
            parts.append(_icon_scaled(name, x, y, 2.0, fg))
            parts.append(_text_label(x, y + 62, name.upper(), fg))
    return _svg(width, height, "".join(parts), "GlyphOS icon contact sheet")


# ---------------------------------------------------------------- build
def build_assets() -> dict[str, str]:
    """Return every generated asset as `relative/path -> file contents`."""
    files: dict[str, str] = {}

    for name in ICON_NAMES:
        for variant in VARIANTS:
            files[f"icons/ui/{variant}/{name}.svg"] = render_icon(name, variant)

    files["icons/branding/glyph-mark.svg"] = _brand_mark()
    files["icons/branding/glyph-mark-transparent.svg"] = _brand_mark_transparent()
    files["icons/branding/glyph-wordmark.svg"] = _wordmark()
    files["icons/branding/glyph-dotmatrix.svg"] = _dot_matrix_specimen()
    files["icons/preview.svg"] = _preview_sheet()

    files["wallpapers/glyphos-grid-dark.svg"] = _wallpaper(DARK, "GlyphOS dark grid wallpaper")
    files["wallpapers/glyphos-grid-light.svg"] = _wallpaper(LIGHT, "GlyphOS light grid wallpaper")

    manifest = {
        "generated_by": "tools/glyph_assets/generate.py",
        "palette": {"dark": DARK, "light": LIGHT},
        "icons": {
            name: {
                variant: f"icons/ui/{variant}/{name}.svg" for variant in VARIANTS
            }
            for name in ICON_NAMES
        },
        "branding": {
            "mark": "icons/branding/glyph-mark.svg",
            "wordmark": "icons/branding/glyph-wordmark.svg",
            "dotmatrix": "icons/branding/glyph-dotmatrix.svg",
            "preview": "icons/preview.svg",
        },
    }
    files["icons/manifest.json"] = json.dumps(manifest, indent=2, sort_keys=True) + "\n"
    return files


def write_assets(out: Path) -> tuple[int, int]:
    """Write changed files; returns `(written, unchanged)`."""
    written = unchanged = 0
    for relative, content in build_assets().items():
        target = out / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        if target.exists() and target.read_text(encoding="utf-8") == content:
            unchanged += 1
            continue
        target.write_text(content, encoding="utf-8")
        written += 1
    return written, unchanged


def check_assets(out: Path) -> list[str]:
    """Return a list of stale/missing/malformed asset diagnostics."""
    problems: list[str] = []
    for relative, content in build_assets().items():
        target = out / relative
        if not target.exists():
            problems.append(f"missing: {relative}")
            continue
        if relative.endswith(".svg"):
            try:
                ET.fromstring(content)
            except ET.ParseError as exc:  # generated markup must always parse
                problems.append(f"malformed generated XML: {relative}: {exc}")
                continue
        committed = target.read_text(encoding="utf-8")
        if committed != content:
            problems.append(f"stale: {relative}")
        if target.suffix == ".svg":
            try:
                ET.fromstring(committed)
            except ET.ParseError as exc:
                problems.append(f"malformed committed XML: {relative}: {exc}")
    with tempfile.TemporaryDirectory(prefix="glyph-assets-") as tmp:
        write_assets(Path(tmp))
    return problems


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--out",
        type=Path,
        default=DEFAULT_OUT,
        help=f"asset root (default: {DEFAULT_OUT})",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="verify committed assets are current and well-formed",
    )
    args = parser.parse_args(argv)

    if args.check:
        problems = check_assets(args.out)
        if problems:
            for problem in problems:
                print(f"glyph-assets: {problem}", file=sys.stderr)
            print(
                f"glyph-assets: {len(problems)} problem(s); "
                "run scripts/gen-assets.sh",
                file=sys.stderr,
            )
            return 1
        print(f"glyph-assets: {len(build_assets())} assets current")
        return 0

    written, unchanged = write_assets(args.out)
    print(
        f"glyph-assets: {written} written, {unchanged} unchanged → {args.out}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
