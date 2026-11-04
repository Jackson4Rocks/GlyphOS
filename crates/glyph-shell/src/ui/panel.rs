//! GlyphOS panel — the OS top bar. Left: app-grid mark (opens the launcher)
//! and real workspace pills. Center: Doto clock, opens the quick flyout.
//! Right: honest system stats from glyph-system caches (each opens Control).

use crate::state::ShellState;
use crate::ui::widget_helpers::*;
use gtk::prelude::*;
use gtk::{glib, Box, Button, Orientation, Window};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer};
use std::sync::Arc;

pub fn build(st: &Arc<ShellState>, app: &gtk::Application) {
    let panel_cfg = st.config.read().unwrap().panel.clone();
    let edge = if panel_cfg.position.is_bottom() {
        Edge::Bottom
    } else {
        Edge::Top
    };
    let win = Window::builder()
        .application(app)
        .title("GlyphOS Panel")
        .build();
    glass_layer(
        &win,
        Layer::Top,
        KeyboardMode::None,
        &[edge, Edge::Left, Edge::Right],
        &[(edge, panel_cfg.margin as i32)],
        0,
        "glyphos-panel",
    );
    win.add_css_class("glyph-root");
    win.add_css_class("glass");
    win.add_css_class("panel");
    if panel_cfg.position.is_bottom() {
        win.add_css_class("panel-bottom");
    }

    let root = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(12)
        .build();
    // `.panel` contributes 12 px of vertical padding; the config height is the
    // real bar height, so the content request excludes that padding.
    root.set_height_request((panel_cfg.height as i32 - 12).max(24));
    win.set_child(Some(&root));

    // ——— left: app-grid mark + real workspace indicators ———
    let left = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(10)
        .build();
    left.append(&logo_button(st));
    if panel_cfg.show_workspaces && !panel_cfg.compact {
        left.append(&vsep());
        let row = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(6)
            .build();
        left.append(&row);
        crate::ui::panel_parts::workspaces_row(&row);
    }
    root.append(&left);

    // ——— center: the clock, clickable → Quick flyout ———
    // Two equal expanding spacers pin the button to the true center.
    // (Nested halign-Center inside hexpand doesn't center in this GTK combo.)
    let sp1 = Box::builder()
        .orientation(Orientation::Horizontal)
        .hexpand(true)
        .build();
    let sp2 = Box::builder()
        .orientation(Orientation::Horizontal)
        .hexpand(true)
        .build();
    root.append(&sp1);
    if panel_cfg.show_clock {
        let clk_btn = Button::builder()
            .css_classes(cls(&["pill", "ndot", "ndot-md", "ink"]))
            .tooltip_text("Calendar · Media · Notifications")
            .build();
        let clock = gtk::Label::builder()
            .css_classes(cls(&["ndot", "ndot-md", "ink"]))
            .build();
        clk_btn.set_child(Some(&clock));
        let tx = st.tx.clone();
        clk_btn.connect_clicked(move |_| {
            tx.send(crate::state::ShellSignal::Window(
                crate::state::Overlay::Quick,
                crate::state::ZAction::Toggle,
            ))
            .ok();
        });
        root.append(&clk_btn);

        // Clock tick lives on the panel (1 s, Doto digits, 24h).
        glib::timeout_add_local(std::time::Duration::from_millis(1000), move || {
            use chrono::Local;
            clock.set_text(&Local::now().format("%H:%M").to_string());
            glib::ControlFlow::Continue
        });
    }
    root.append(&sp2);

    // ——— right: honest system indicators ———
    if panel_cfg.show_stats {
        let right = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(8)
            .build();
        root.append(&right);
        crate::ui::panel_parts::stats_cluster(&right, st);
    }

    // This GTK/gtk4-layer-shell combo no longer maps creation-time windows
    // implicitly (verified 2026-10: old build failed identically); the panel
    // is always visible, so present immediately.
    win.present();
    crate::ui::layout::track(crate::ui::layout::Surface::Panel, &win);
}

/// 2×2 app-grid mark on a button: rounded tiles, asymmetric fills, a single
/// red accent tile. Clicking it opens the app launcher — an original mark, a
/// nod to launcher grids, not a Windows clone.
fn logo_button(st: &Arc<ShellState>) -> gtk::Button {
    use gtk::Grid;

    let g = Grid::builder().row_spacing(3).column_spacing(3).build();
    let tile = |class: &str, col: i32, row: i32| {
        g.attach(
            &gtk::Box::builder()
                .width_request(9)
                .height_request(9)
                .css_classes(cls(&["logo-tile", class]))
                .build(),
            col,
            row,
            1,
            1,
        );
    };
    // Arrangement: solid / accent / outlined / dim.
    tile("t1", 0, 0);
    tile("t2", 1, 0);
    tile("t3", 0, 1);
    tile("t4", 1, 1);

    let btn = Button::builder()
        .css_classes(cls(&["logo-btn"]))
        .tooltip_text("Apps — Glyph Command")
        .build();
    btn.set_child(Some(&g));
    let tx = st.tx.clone();
    btn.connect_clicked(move |_| {
        tx.send(crate::state::ShellSignal::Window(
            crate::state::Overlay::Command,
            crate::state::ZAction::Toggle,
        ))
        .ok();
    });
    btn
}
