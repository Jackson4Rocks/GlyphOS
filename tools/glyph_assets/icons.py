"""Minimal high-contrast SVG icon library.

Every icon is drawn on a 24×24 grid with a 1.6px stroke, square caps and
miter joins — geometric, legible at 16px, and intentionally free of rounded
"friendly" blobs. `currentColor` is driven by the root `color` attribute so
the same geometry is emitted for white, black and accent variants.
"""

from __future__ import annotations

from .palette import ACCENT, VARIANTS


def _strokes(inner: str, width: float = 1.6) -> str:
    return (
        f'<g fill="none" stroke="currentColor" stroke-width="{width}" '
        f'stroke-linecap="square" stroke-linejoin="miter">{inner}</g>'
    )


_BODIES: dict[str, str] = {
    "launcher": (
        '<rect x="3" y="3" width="8" height="8" rx="1.5" fill="currentColor"/>'
        f'<rect x="13" y="3" width="8" height="8" rx="1.5" fill="{ACCENT}"/>'
        '<rect x="3" y="13" width="8" height="8" rx="1.5" fill="none" '
        'stroke="currentColor" stroke-width="1.6"/>'
        '<rect x="13" y="13" width="8" height="8" rx="1.5" fill="currentColor" opacity="0.45"/>'
    ),
    "wifi": _strokes(
        '<path d="M2.5 8.5C5.2 6.2 8.4 5 12 5s6.8 1.2 9.5 3.5"/>'
        '<path d="M5.8 12.2C7.6 10.8 9.7 10.1 12 10.1s4.4.7 6.2 2.1"/>'
        '<path d="M9 15.7c.9-.7 1.9-1 3-1s2.1.3 3 1"/>'
        '<circle cx="12" cy="18.4" r="1.2" fill="currentColor" stroke="none"/>'
    ),
    "wifi-off": (
        _strokes(
            '<path d="M2.5 8.5C5.2 6.2 8.4 5 12 5s6.8 1.2 9.5 3.5"/>'
            '<path d="M5.8 12.2C7.6 10.8 9.7 10.1 12 10.1s4.4.7 6.2 2.1"/>'
        )
        + f'<path d="M3 3 21 21" stroke="{ACCENT}" stroke-width="2.2" '
        'stroke-linecap="square"/>'
    ),
    "battery": _strokes(
        '<rect x="2.5" y="7" width="17" height="10" rx="1"/>'
        '<line x1="21.5" y1="10.5" x2="21.5" y2="13.5"/>'
        '<rect x="5" y="9.5" width="5" height="5" fill="currentColor" stroke="none" opacity="0.4"/>'
        '<rect x="10.5" y="9.5" width="5" height="5" fill="currentColor" stroke="none"/>'
    ),
    "battery-charging": (
        _strokes(
            '<rect x="2.5" y="7" width="17" height="10" rx="1"/>'
            '<line x1="21.5" y1="10.5" x2="21.5" y2="13.5"/>'
        )
        + f'<path d="M12.8 6.8 8 13h3.5l-1 4.4L17 11h-3.6z" fill="{ACCENT}"/>'
    ),
    "volume": _strokes(
        '<path d="M4 9.5h3.3L12 6.2v11.6L7.3 14.5H4z"/>'
        '<path d="M15 9c1.2 1.7 1.2 3.9 0 5.6"/>'
        '<path d="M17.5 7c2.2 2.9 2.2 6.1 0 9"/>'
    ),
    "volume-muted": (
        _strokes('<path d="M4 9.5h3.3L12 6.2v11.6L7.3 14.5H4z"/>')
        + f'<path d="M15 9.5 20 14.5M20 9.5 15 14.5" stroke="{ACCENT}" '
        'stroke-width="1.8" stroke-linecap="square"/>'
    ),
    "settings": _strokes(
        '<line x1="3" y1="6" x2="7.5" y2="6"/><line x1="11.5" y1="6" x2="21" y2="6"/>'
        '<rect x="8.2" y="3.8" width="2.6" height="4.4" fill="currentColor" stroke="none"/>'
        '<line x1="3" y1="12" x2="14.5" y2="12"/><line x1="18.5" y1="12" x2="21" y2="12"/>'
        '<rect x="15.2" y="9.8" width="2.6" height="4.4" fill="currentColor" stroke="none"/>'
        '<line x1="3" y1="18" x2="5.5" y2="18"/><line x1="9.5" y1="18" x2="21" y2="18"/>'
        '<rect x="6.2" y="15.8" width="2.6" height="4.4" fill="currentColor" stroke="none"/>'
    ),
    "trash": _strokes(
        '<line x1="3.5" y1="6.5" x2="20.5" y2="6.5"/>'
        '<path d="M9 6.5V4h6v2.5"/>'
        '<path d="M5.5 6.5 6.5 21h11l1-14.5"/>'
        '<line x1="10" y1="10" x2="10" y2="17"/><line x1="14" y1="10" x2="14" y2="17"/>'
    ),
    "bluetooth": _strokes(
        '<path d="M6.5 7.5 17.5 16.5 12 21V3l5.5 4.5L6.5 16.5"/>'
    ),
    "bluetooth-off": (
        _strokes('<path d="M6.5 7.5 17.5 16.5 12 21V3l5.5 4.5L6.5 16.5"/>')
        + f'<path d="M3 3 21 21" stroke="{ACCENT}" stroke-width="2.2" '
        'stroke-linecap="square"/>'
    ),
    "brightness": _strokes(
        '<circle cx="12" cy="12" r="3.2"/>'
        '<line x1="12" y1="2" x2="12" y2="5"/><line x1="12" y1="19" x2="12" y2="22"/>'
        '<line x1="2" y1="12" x2="5" y2="12"/><line x1="19" y1="12" x2="22" y2="12"/>'
        '<line x1="4.9" y1="4.9" x2="7" y2="7"/><line x1="17" y1="17" x2="19.1" y2="19.1"/>'
        '<line x1="19.1" y1="4.9" x2="17" y2="7"/><line x1="7" y1="17" x2="4.9" y2="19.1"/>'
    ),
    "notifications": _strokes(
        '<path d="M6 17h12l-1.5-2.5V10a4.5 4.5 0 0 0-9 0v4.5z"/>'
        '<path d="M10 20a2 2 0 0 0 4 0"/>'
    ),
    "search": _strokes(
        '<circle cx="10" cy="10" r="5.5"/><line x1="14" y1="14" x2="20" y2="20"/>'
    ),
    "power": _strokes(
        '<line x1="12" y1="3" x2="12" y2="12"/>'
        '<path d="M6.5 6.5a7 7 0 1 0 11 0"/>'
    ),
    "close": _strokes('<path d="M5 5 19 19M19 5 5 19"/>'),
    "chevron-down": _strokes('<path d="M5 9l7 7 7-7"/>'),
    "chevron-up": _strokes('<path d="M5 15l7-7 7 7"/>'),
    "chevron-right": _strokes('<path d="M9 5l7 7-7 7"/>'),
    "terminal": _strokes(
        '<rect x="2.5" y="4.5" width="19" height="15" rx="1"/>'
        '<path d="M6.5 9l3 3-3 3"/><line x1="12.5" y1="15" x2="17" y2="15"/>'
    ),
    "files": _strokes(
        '<path d="M3.5 6.5h6l2 2h9v10.5h-17z"/>'
        '<path d="M3.5 10.5h17"/>'
    ),
    "monitor": _strokes(
        '<rect x="2.5" y="4" width="19" height="13" rx="1"/>'
        '<line x1="12" y1="17" x2="12" y2="21"/><line x1="8" y1="21" x2="16" y2="21"/>'
    ),
    "store": _strokes(
        '<path d="M4 8h16l-1.5 13h-13z"/>'
        '<path d="M8.5 8V6.5a3.5 3.5 0 0 1 7 0V8"/>'
    ),
    "check": _strokes('<path d="M4.5 12.5l5 5 10-11"/>'),
    "grid": (
        '<g fill="currentColor">'
        + "".join(
            f'<rect x="{x}" y="{y}" width="2.6" height="2.6"/>'
            for y in (4, 10.7, 17.4)
            for x in (4, 10.7, 17.4)
        )
        + "</g>"
    ),
}

ICON_NAMES: tuple[str, ...] = tuple(sorted(_BODIES))
# The six icons explicitly required by the product brief are guaranteed here.
REQUIRED_ICONS = ("launcher", "wifi", "battery", "volume", "settings", "trash")


def render_icon(name: str, variant: str = "white", size: int = 24) -> str:
    """Return a standalone SVG document for `name` in a palette variant."""
    if name not in _BODIES:
        raise KeyError(f"unknown GlyphOS icon: {name}")
    if variant not in VARIANTS:
        raise KeyError(f"unknown icon variant: {variant}")
    color = VARIANTS[variant]
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" '
        f'height="{size}" viewBox="0 0 24 24" fill="none" color="{color}" '
        f'role="img" aria-label="{name}">\n{_BODIES[name]}\n</svg>\n'
    )


def icon_body(name: str) -> str:
    """Raw body markup, for composing preview sheets and compound marks."""
    return _BODIES[name]
