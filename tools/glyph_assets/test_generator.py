"""Stdlib-only tests for the asset pipeline (`python3 -m unittest`)."""

from __future__ import annotations

import json
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

from .dotfont import GLYPHS, render_text_svg, text_size
from .generate import DEFAULT_OUT, build_assets, check_assets
from .icons import ICON_NAMES, REQUIRED_ICONS, render_icon
from .palette import ACCENT, DARK, PURE_WHITE, VARIANTS


class DotFontTests(unittest.TestCase):
    def test_font_covers_ascii_identity_set(self) -> None:
        for char in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789:.-/+?!":
            self.assertIn(char, GLYPHS)
            self.assertEqual(len(GLYPHS[char]), 7)
            self.assertTrue(all(len(row) == 5 for row in GLYPHS[char]))

    def test_rendered_text_is_valid_svg_and_scales(self) -> None:
        small = render_text_svg("GLYPHOS", dot=4)
        large = render_text_svg("GLYPHOS", dot=8)
        ET.fromstring(small)
        ET.fromstring(large)
        self.assertGreater(text_size("GLYPHOS", 8)[0], text_size("GLYPHOS", 4)[0])
        self.assertIn("aria-label=\"GLYPHOS\"", small)


class IconTests(unittest.TestCase):
    def test_required_icons_exist(self) -> None:
        for name in ("launcher", "wifi", "battery", "volume", "settings", "trash"):
            self.assertIn(name, ICON_NAMES)
            self.assertIn(name, REQUIRED_ICONS)

    def test_every_variant_parses_and_uses_variant_color(self) -> None:
        for name in ICON_NAMES:
            for variant, color in VARIANTS.items():
                svg = render_icon(name, variant)
                root = ET.fromstring(svg)
                self.assertEqual(root.attrib["color"], color)
                self.assertEqual(root.attrib["viewBox"], "0 0 24 24")

    def test_unknown_icon_is_rejected(self) -> None:
        with self.assertRaises(KeyError):
            render_icon("not-a-real-icon")


class GeneratedTreeTests(unittest.TestCase):
    def test_asset_set_is_complete_and_current(self) -> None:
        assets = build_assets()
        self.assertGreaterEqual(len(assets), 80)
        for name, content in assets.items():
            if name.endswith(".svg"):
                ET.fromstring(content)
        self.assertEqual(check_assets(DEFAULT_OUT), [])

    def test_manifest_paths_resolve(self) -> None:
        manifest = json.loads(build_assets()["icons/manifest.json"])
        for variants in manifest["icons"].values():
            for relative in variants.values():
                self.assertTrue((DEFAULT_OUT / relative).exists(), relative)
        self.assertTrue(manifest["branding"]["wordmark"].endswith(".svg"))

    def test_palette_matches_rust_tokens(self) -> None:
        rust = (DEFAULT_OUT.parent / "crates/glyph-core/src/tokens.rs").read_text()
        self.assertIn(DARK["bg_root"], rust)
        self.assertIn(DARK["surface_elevated"], rust)
        self.assertIn(DARK["surface_raised"], rust)
        self.assertIn(ACCENT, rust)
        self.assertIn(PURE_WHITE, rust)


if __name__ == "__main__":
    unittest.main()
