//! Panel internals split from panel.rs.

use crate::compositor;
use crate::ui::widget_helpers::*;
use gtk::prelude::*;
use gtk::{glib, Box, Button, Image, Label};
use std::sync::Arc;

/// Real workspace indicator row: one dot per existing workspace, active one
/// highlighted. Reads from the cached compositor state (no main-thread IPC).
pub fn workspaces_row(row: &Box) {
    let row = row.clone();
    glib::timeout_add_local(std::time::Duration::from_millis(700), move || {
        // Remove stale children.
        while let Some(child) = row.first_child() {
            child.unparent();
        }
        for (id, _name, active) in compositor::ws_cache().read().unwrap().iter().cloned() {
            let btn = Button::builder()
                .label(workspace_label(active))
                .css_classes(cls(&[
                    "workspace-pill",
                    if active { "focused" } else { "dim" },
                ]))
                .tooltip_text(format!("Workspace {id}"))
                .build();
            btn.set_margin_start(2);
            btn.set_margin_end(2);
            let idc = id;
            btn.connect_clicked(move |_| compositor::switch_workspace(idc as u32));
            row.append(&btn);
        }
        glib::ControlFlow::Continue
    });
}

fn workspace_label(active: bool) -> String {
    if active {
        "•••".into()
    } else {
        "•".into()
    }
}

/// Honest system-stat cluster with 1-second refresh, driven by real adapters
/// through the glyph-system cached snapshot. Each entry opens the Control
/// Center on click (real destination, not decoration).
pub fn stats_cluster(root: &Box, st: &Arc<crate::state::ShellState>) {
    use crate::state::{Overlay, ShellSignal, ZAction};

    let net_icon = status_icon();
    let audio_icon = status_icon();
    let bt_icon = status_icon();
    let bat_icon = status_icon();
    let net = Label::builder().css_classes(cls(&["dim", "body"])).build();
    let audio_label = Label::builder().css_classes(cls(&["dim", "body"])).build();
    let bt = Label::builder().css_classes(cls(&["dim", "body"])).build();
    let bat = Label::builder().css_classes(cls(&["dim", "body"])).build();

    let tick_net_icon = net_icon.clone();
    let tick_audio_icon = audio_icon.clone();
    let tick_bt_icon = bt_icon.clone();
    let tick_bat_icon = bat_icon.clone();
    let tick_net = net.clone();
    let tick_audio = audio_label.clone();
    let tick_bt = bt.clone();
    let tick_bat = bat.clone();
    let tick_st = Arc::clone(st);
    glib::timeout_add_local(std::time::Duration::from_millis(1000), move || {
        let snap = glyph_system::events::snap_cache()
            .read()
            .map(|s| s.clone())
            .unwrap_or_default();
        let variant = if tick_st
            .config
            .read()
            .map(|c| c.theme.effective_appearance().0)
            .unwrap_or(true)
        {
            "white"
        } else {
            "black"
        };
        let set = |img: &Image, name: &str| {
            let path = tick_st
                .paths
                .assets_dir
                .join("icons/ui")
                .join(variant)
                .join(format!("{name}.svg"));
            if path.exists() {
                img.set_from_file(Some(path));
                img.set_visible(true);
            } else {
                img.set_visible(false);
            }
        };

        match snap.network.state.as_str() {
            "connected" => {
                set(&tick_net_icon, "wifi");
                tick_net.set_text(&format!(
                    "{}{}",
                    snap.network.strength,
                    if snap.network.ethernet_connected {
                        "⎆"
                    } else {
                        ""
                    }
                ));
            }
            "connecting" => {
                set(&tick_net_icon, "wifi");
                tick_net.set_text("…");
            }
            _ => {
                set(&tick_net_icon, "wifi-off");
                tick_net.set_text("off");
            }
        }

        if snap.audio.muted {
            set(&tick_audio_icon, "volume-muted");
            tick_audio.set_text("mute");
        } else {
            set(&tick_audio_icon, "volume");
            tick_audio.set_text(&format!("{}%", snap.audio.volume));
        }

        if !snap.bluetooth.available {
            tick_bt_icon.set_visible(false);
            tick_bt.set_text("");
        } else if snap.bluetooth.powered {
            set(&tick_bt_icon, "bluetooth");
            tick_bt.set_text("on");
        } else {
            set(&tick_bt_icon, "bluetooth-off");
            tick_bt.set_text("off");
        }

        if snap.battery.available {
            if snap.battery.status == "Charging" {
                set(&tick_bat_icon, "battery-charging");
            } else {
                set(&tick_bat_icon, "battery");
            }
            tick_bat.set_text(&format!("{}%", snap.battery.percent));
        } else {
            tick_bat_icon.set_visible(false);
            tick_bat.set_text("");
        }
        glib::ControlFlow::Continue
    });

    // Right-side entries are one-button access to the Control Center.
    for (icon, label) in [
        (net_icon, net),
        (audio_icon, audio_label),
        (bt_icon, bt),
        (bat_icon, bat),
    ] {
        let line = Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(5)
            .build();
        line.append(&icon);
        line.append(&label);
        let btn = Button::builder()
            .css_classes(cls(&["pill", "panel-stat"]))
            .build();
        btn.set_child(Some(&line));
        let tx = st.tx.clone();
        btn.connect_clicked(move |_| {
            tx.send(ShellSignal::Window(Overlay::Control, ZAction::Toggle))
                .ok();
        });
        root.append(&btn);
    }
}

fn status_icon() -> Image {
    let image = Image::new();
    image.set_pixel_size(14);
    image.set_valign(gtk::Align::Center);
    image
}
/// Dot-matrix clock text; respects nothing extra yet (24h default).
fn local_clock() -> String {
    use chrono::Local;
    Local::now().format("%H:%M").to_string()
}
