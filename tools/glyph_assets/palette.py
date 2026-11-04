"""The canonical GlyphOS palette.

Keep these values in sync with `crates/glyph-core/src/tokens.rs`. The asset
pipeline is dependency-free on purpose, so it cannot import Rust constants;
the test suite compares the documented hex values in both places.
"""

AMOLED_BLACK = "#000000"
MID_GRAY = "#121212"
MID_GRAY_RAISED = "#1F1F1F"
PURE_WHITE = "#FFFFFF"
INK_DIM = "#ADADAD"
ACCENT = "#D71921"

DARK = {
    "bg_root": AMOLED_BLACK,
    "surface": AMOLED_BLACK,
    "surface_elevated": MID_GRAY,
    "surface_raised": MID_GRAY_RAISED,
    "ink": PURE_WHITE,
    "ink_dim": INK_DIM,
    "accent": ACCENT,
}

LIGHT = {
    "bg_root": "#FAFAF8",
    "surface": "#FFFFFF",
    "surface_elevated": "#FFFFFF",
    "surface_raised": "#F2F2EF",
    "ink": "#101010",
    "ink_dim": "#5C5C5C",
    "accent": ACCENT,
}

# Theme variants emitted for every icon.
VARIANTS = {
    "white": PURE_WHITE,
    "black": "#101010",
    "accent": ACCENT,
}

# Variant → directory used by consumers that need a specific contrast pair.
VARIANT_DIRS = {
    "white": "white",
    "black": "black",
    "accent": "accent",
}
