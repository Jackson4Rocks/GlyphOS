"""Deterministic, dependency-free asset generator for GlyphOS.

The generator is the source of truth for the shipped SVG icon set, dot-matrix
brand marks and wallpaper geometry. It intentionally uses only the Python
standard library so a fresh checkout can rebuild assets before Rust/GTK is
installed.
"""

from .palette import ACCENT, DARK, LIGHT
from .dotfont import render_text_svg
from .icons import ICON_NAMES, render_icon

__all__ = ["ACCENT", "DARK", "LIGHT", "ICON_NAMES", "render_icon", "render_text_svg"]
