"""A 5×7 dot-matrix font rendered to SVG.

This is the fallback identity face for places where a licensed NDot install
is unavailable (splash marks, generated wallpapers, README assets). The shell
itself uses a real font file; this renderer guarantees the visual language is
reproducible on any machine with Python and no font packages.
"""

from __future__ import annotations

# 5 columns × 7 rows, top row first. Uppercase-only by design.
GLYPHS: dict[str, tuple[str, ...]] = {
    "A": ("01110", "10001", "10001", "11111", "10001", "10001", "10001"),
    "B": ("11110", "10001", "10001", "11110", "10001", "10001", "11110"),
    "C": ("01111", "10000", "10000", "10000", "10000", "10000", "01111"),
    "D": ("11110", "10001", "10001", "10001", "10001", "10001", "11110"),
    "E": ("11111", "10000", "10000", "11110", "10000", "10000", "11111"),
    "F": ("11111", "10000", "10000", "11110", "10000", "10000", "10000"),
    "G": ("01111", "10000", "10000", "10111", "10001", "10001", "01110"),
    "H": ("10001", "10001", "10001", "11111", "10001", "10001", "10001"),
    "I": ("11111", "00100", "00100", "00100", "00100", "00100", "11111"),
    "J": ("00111", "00010", "00010", "00010", "00010", "10010", "01100"),
    "K": ("10001", "10010", "10100", "11000", "10100", "10010", "10001"),
    "L": ("10000", "10000", "10000", "10000", "10000", "10000", "11111"),
    "M": ("10001", "11011", "10101", "10101", "10001", "10001", "10001"),
    "N": ("10001", "11001", "10101", "10011", "10001", "10001", "10001"),
    "O": ("01110", "10001", "10001", "10001", "10001", "10001", "01110"),
    "P": ("11110", "10001", "10001", "11110", "10000", "10000", "10000"),
    "Q": ("01110", "10001", "10001", "10001", "10101", "10010", "01101"),
    "R": ("11110", "10001", "10001", "11110", "10100", "10010", "10001"),
    "S": ("01111", "10000", "10000", "01110", "00001", "00001", "11110"),
    "T": ("11111", "00100", "00100", "00100", "00100", "00100", "00100"),
    "U": ("10001", "10001", "10001", "10001", "10001", "10001", "01110"),
    "V": ("10001", "10001", "10001", "10001", "10001", "01010", "00100"),
    "W": ("10001", "10001", "10001", "10101", "10101", "11011", "10001"),
    "X": ("10001", "10001", "01010", "00100", "01010", "10001", "10001"),
    "Y": ("10001", "10001", "01010", "00100", "00100", "00100", "00100"),
    "Z": ("11111", "00001", "00010", "00100", "01000", "10000", "11111"),
    "0": ("01110", "10001", "10011", "10101", "11001", "10001", "01110"),
    "1": ("00100", "01100", "00100", "00100", "00100", "00100", "01110"),
    "2": ("01110", "10001", "00001", "00010", "00100", "01000", "11111"),
    "3": ("11110", "00001", "00001", "01110", "00001", "00001", "11110"),
    "4": ("00010", "00110", "01010", "10010", "11111", "00010", "00010"),
    "5": ("11111", "10000", "10000", "11110", "00001", "00001", "11110"),
    "6": ("01110", "10000", "10000", "11110", "10001", "10001", "01110"),
    "7": ("11111", "00001", "00010", "00100", "01000", "01000", "01000"),
    "8": ("01110", "10001", "10001", "01110", "10001", "10001", "01110"),
    "9": ("01110", "10001", "10001", "01111", "00001", "00001", "01110"),
    ":": ("00000", "00100", "00100", "00000", "00100", "00100", "00000"),
    ".": ("00000", "00000", "00000", "00000", "00000", "00110", "00110"),
    "-": ("00000", "00000", "00000", "11111", "00000", "00000", "00000"),
    "/": ("00001", "00010", "00010", "00100", "01000", "01000", "10000"),
    "+": ("00000", "00100", "00100", "11111", "00100", "00100", "00000"),
    "?": ("01110", "10001", "00001", "00010", "00100", "00000", "00100"),
    "!": ("00100", "00100", "00100", "00100", "00100", "00000", "00100"),
    " ": ("00000", "00000", "00000", "00000", "00000", "00000", "00000"),
}

GAP_X = 3  # dot gaps inside one glyph cell
GAP_Y = 3
GLYPH_GAP = 8  # extra gap between characters
COLS = 5
ROWS = 7


def _cell_width(dot: int) -> int:
    return COLS * dot + (COLS - 1) * GAP_X


def _cell_height(dot: int) -> int:
    return ROWS * dot + (ROWS - 1) * GAP_Y


def text_size(text: str, dot: int = 6) -> tuple[int, int]:
    """Width/height of a rendered line, excluding padding."""
    if not text:
        return (0, _cell_height(dot))
    width = len(text) * _cell_width(dot) + (len(text) - 1) * GLYPH_GAP
    return (width, _cell_height(dot))


def _render_glyph(char: str, x: int, y: int, dot: int, color: str) -> list[str]:
    pattern = GLYPHS.get(char.upper(), GLYPHS[" "])
    rects: list[str] = []
    for row, bits in enumerate(pattern):
        for col, bit in enumerate(bits):
            if bit != "1":
                continue
            rx = x + col * (dot + GAP_X)
            ry = y + row * (dot + GAP_Y)
            radius = max(1, round(dot * 0.16))
            rects.append(
                f'<rect x="{rx}" y="{ry}" width="{dot}" height="{dot}" '
                f'rx="{radius}" fill="{color}"/>'
            )
    return rects


def render_text_group(
    text: str,
    x: int = 0,
    y: int = 0,
    dot: int = 6,
    color: str = "#FFFFFF",
) -> str:
    """Render a dot-matrix line as an SVG `<g>` (for embedding)."""
    parts = [f'<g aria-label="{text}" transform="translate({x} {y})">']
    cursor = 0
    for char in text:
        parts.extend(_render_glyph(char, cursor, 0, dot, color))
        cursor += _cell_width(dot) + GLYPH_GAP
    parts.append("</g>")
    return "\n".join(parts)


def render_text_svg(
    text: str,
    dot: int = 6,
    color: str = "#FFFFFF",
    background: str | None = None,
    padding: int = 18,
) -> str:
    """Standalone SVG containing one dot-matrix line."""
    width, height = text_size(text, dot)
    width += padding * 2
    height += padding * 2
    bg = (
        f'<rect width="100%" height="100%" fill="{background}"/>'
        if background
        else ""
    )
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" '
        f'height="{height}" viewBox="0 0 {width} {height}" '
        f'role="img" aria-label="{text}">\n{bg}\n'
        f'{render_text_group(text, padding, padding, dot, color)}\n</svg>\n'
    )
