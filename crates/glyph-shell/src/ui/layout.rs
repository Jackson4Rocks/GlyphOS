//! One layout pass for every layer-shell surface.
//!
//! The panel can sit on the top or bottom edge; command, quick flyout, dock
//! and desktop widgets re-anchor around it. Surface builders register here
//! once, then `apply()` is called at startup and on every `reload-theme` so
//! `glyphos.toml` edits move the real bar without restarting the shell.

use glyph_core::{Config, PanelPosition};
use gtk::prelude::*;
use gtk::Window;
use gtk4_layer_shell::{Edge, LayerShell};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Panel,
    Dock,
    Command,
    Quick,
    Widgets,
}

struct Tracked {
    surface: Surface,
    window: Window,
}

thread_local! {
    static TRACKED: std::cell::RefCell<Vec<Tracked>> = const {
        std::cell::RefCell::new(Vec::new())
    };
}

/// Register a surface once, immediately after it is built.
pub fn track(surface: Surface, window: &Window) {
    TRACKED.with(|tracked| {
        tracked.borrow_mut().push(Tracked {
            surface,
            window: window.clone(),
        })
    });
}

/// Re-anchor all registered surfaces from the current configuration.
pub fn apply(config: &Config) {
    TRACKED.with(|tracked| {
        for item in tracked.borrow().iter() {
            match item.surface {
                Surface::Panel => {
                    let bottom = config.panel.position == PanelPosition::Bottom;
                    anchor_vertical(&item.window, bottom);
                    item.window.set_margin(
                        if bottom { Edge::Bottom } else { Edge::Top },
                        config.panel.margin as i32,
                    );
                }
                Surface::Dock => {
                    // The dock is always bottom-anchored; when the panel also
                    // owns the bottom edge, lift the dock clear of the bar.
                    let margin = if config.panel.position == PanelPosition::Bottom {
                        config.panel.height as i32 + config.panel.margin as i32 + 10
                    } else {
                        10
                    };
                    anchor_vertical(&item.window, true);
                    item.window.set_margin(Edge::Bottom, margin);
                }
                Surface::Command => {
                    let (bottom, margin) = popover_anchor(config, config.panel.height as i32 + 22);
                    anchor_vertical(&item.window, bottom);
                    item.window
                        .set_margin(if bottom { Edge::Bottom } else { Edge::Top }, margin);
                }
                Surface::Quick => {
                    let (bottom, margin) = popover_anchor(config, config.panel.height as i32 + 58);
                    anchor_vertical(&item.window, bottom);
                    item.window
                        .set_margin(if bottom { Edge::Bottom } else { Edge::Top }, margin);
                }
                Surface::Widgets => {
                    let pos = config.widgets.position;
                    item.window.set_anchor(Edge::Left, pos.is_left());
                    item.window.set_anchor(Edge::Right, !pos.is_left());
                    let vertical = if pos.is_bottom() {
                        Edge::Bottom
                    } else {
                        Edge::Top
                    };
                    item.window.set_anchor(Edge::Top, !pos.is_bottom());
                    item.window.set_anchor(Edge::Bottom, pos.is_bottom());
                    let near_panel = (pos.is_bottom()
                        && config.panel.position == PanelPosition::Bottom)
                        || (!pos.is_bottom() && config.panel.position == PanelPosition::Top);
                    let margin = config.widgets.margin as i32
                        + if near_panel {
                            config.panel.height as i32 + config.panel.margin as i32
                        } else {
                            0
                        };
                    item.window.set_margin(Edge::Top, 0);
                    item.window.set_margin(Edge::Bottom, 0);
                    item.window.set_margin(vertical, margin);
                    if config.widgets.enabled {
                        item.window.present();
                    } else if item.window.is_visible() {
                        item.window.set_visible(false);
                    }
                }
            }
        }
    });
}

/// `(is_bottom, margin)` for a popover tied to the panel edge.
pub fn popover_anchor(config: &Config, extra: i32) -> (bool, i32) {
    let bottom = config.panel.position == PanelPosition::Bottom;
    let margin = config.panel.margin as i32 + extra;
    (bottom, margin)
}

fn anchor_vertical(window: &Window, bottom: bool) {
    window.set_anchor(Edge::Top, !bottom);
    window.set_anchor(Edge::Bottom, bottom);
    if bottom {
        window.set_margin(Edge::Top, 0);
    } else {
        window.set_margin(Edge::Bottom, 0);
    }
}
