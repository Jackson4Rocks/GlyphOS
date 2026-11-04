//! GlyphOS configuration: load / save `glyphos.toml`, expose typed sections.

use crate::tokens::Tokens;
use crate::Paths;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Dock configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DockSection {
    pub pinned: Vec<String>,
    pub position: DockPosition,
    pub icon_size: u16,
    pub autohide: bool,
}

impl Default for DockSection {
    fn default() -> Self {
        Self {
            pinned: vec![
                "glyphos-terminal".into(),
                "glyphos-files".into(),
                "glyphos-settings".into(),
                "glyphos-store".into(),
                "glyphos-monitor".into(),
            ],
            position: DockPosition::Bottom,
            icon_size: 44,
            autohide: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockPosition {
    Bottom,
    Left,
    Right,
}

/// Which screen edge owns the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PanelPosition {
    #[default]
    Top,
    Bottom,
}

impl PanelPosition {
    pub fn is_bottom(self) -> bool {
        matches!(self, Self::Bottom)
    }
}

/// Panel geometry and composition. Position changes are applied live through
/// the shell layout pass; composition toggles apply on the next shell start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelSection {
    pub position: PanelPosition,
    /// Total bar height in logical pixels (including internal padding).
    pub height: u16,
    /// Gap between the bar and its screen edge.
    pub margin: u16,
    pub show_workspaces: bool,
    pub show_clock: bool,
    pub show_stats: bool,
    /// Hides the workspace row and stat labels, keeping status icons.
    pub compact: bool,
}

impl Default for PanelSection {
    fn default() -> Self {
        Self {
            position: PanelPosition::Top,
            height: 40,
            margin: 0,
            show_workspaces: true,
            show_clock: true,
            show_stats: true,
            compact: false,
        }
    }
}

/// Corner used by the floating desktop-widget stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum WidgetPosition {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

impl WidgetPosition {
    pub fn is_left(self) -> bool {
        matches!(self, Self::TopLeft | Self::BottomLeft)
    }

    pub fn is_bottom(self) -> bool {
        matches!(self, Self::BottomLeft | Self::BottomRight)
    }
}

/// Desktop widget engine configuration. Layout/isolation changes are applied
/// live; adding or removing individual cards rebuilds the widget stack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WidgetsSection {
    pub enabled: bool,
    pub position: WidgetPosition,
    /// Inset from the screen edge (and from the panel) in logical pixels.
    pub margin: u16,
    /// Card stack width in logical pixels.
    pub width: u16,
    pub clock: bool,
    pub system: bool,
}

impl Default for WidgetsSection {
    fn default() -> Self {
        Self {
            enabled: true,
            position: WidgetPosition::TopRight,
            margin: 24,
            width: 292,
            clock: true,
            system: true,
        }
    }
}

/// Third-party apps the shell launches via Glyph Command / dock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppEntry {
    /// Human name.
    pub name: String,
    /// Executable as launched.
    pub exec: String,
    /// Short TUI-ish description for the command bar.
    pub description: String,
    /// Optional icon (desktop-file name or path).
    pub icon: Option<String>,
}

/// Root config schema. Serialized at `~/.config/glyphos/glyphos.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    /// Aesthetic tokens (theme, glass, scale, fonts).
    pub theme: Tokens,
    pub panel: PanelSection,
    pub dock: DockSection,
    /// Floating desktop widget engine.
    pub widgets: WidgetsSection,
    /// Extra applications configured by the user.
    #[serde(rename = "apps")]
    pub apps: Vec<AppEntry>,
    /// Wallpaper path (absolute or `assets-wallpapers:<file>`).
    pub wallpaper: Option<String>,
}

impl Config {
    /// Locate the config file on disk without creating it.
    pub fn file_path(paths: &Paths) -> PathBuf {
        paths.config_dir.join("glyphos.toml")
    }

    pub fn load(paths: &Paths) -> Result<Self, String> {
        let f = Self::file_path(paths);
        let text = std::fs::read_to_string(&f).map_err(|e| format!("read {}: {e}", f.display()))?;
        let cfg: Config = toml::from_str(&text).map_err(|e| format!("parse glyphos.toml: {e}"))?;
        Ok(cfg)
    }

    pub fn save(&self, paths: &Paths) -> Result<(), String> {
        let f = Self::file_path(paths);
        if let Some(dir) = f.parent() {
            std::fs::create_dir_all(dir).ok();
        }
        let s = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&f, s).map_err(|e| format!("write {}: {e}", f.display()))
    }

    /// Load-once-and-create-if-missing helper for the shell.
    pub fn load_or_default(paths: &Paths) -> Self {
        Self::load(paths).unwrap_or_else(|_| {
            let c = Self::default();
            let _ = c.save(paths);
            c
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_and_widget_sections_parse_with_defaults() {
        let cfg: Config = toml::from_str(
            r#"
            [panel]
            position = "bottom"
            height = 44

            [widgets]
            position = "bottom-left"
            width = 320
            "#,
        )
        .expect("config parses");
        assert_eq!(cfg.panel.position, PanelPosition::Bottom);
        assert_eq!(cfg.panel.height, 44);
        // Unspecified switches keep their default.
        assert!(cfg.panel.show_clock);
        assert_eq!(cfg.widgets.position, WidgetPosition::BottomLeft);
        assert_eq!(cfg.widgets.width, 320);
        assert!(cfg.widgets.enabled);
    }

    #[test]
    fn config_roundtrips_through_toml() {
        let cfg = Config::default();
        let encoded = toml::to_string_pretty(&cfg).expect("serializes");
        let decoded: Config = toml::from_str(&encoded).expect("deserializes");
        assert_eq!(cfg, decoded);
    }
}
