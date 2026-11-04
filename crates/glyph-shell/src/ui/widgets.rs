//! Floating desktop widget engine.
//!
//! Two production widgets, both driven by real state:
//!   • dot-matrix clock — chrono local time, a 24-dot hour meter;
//!   • system monitor — `/proc/stat`, `/proc/meminfo`, `/proc/loadavg` plus
//!     the battery adapter snapshot, rendered as retro dot meters.
//!
//! The engine is a bottom layer-shell surface pinned to a screen corner. It
//! sits above the wallpaper and below application windows, so it behaves like
//! a desktop widget instead of stealing focus from real work.

use crate::state::ShellState;
use crate::ui::layout::{self, Surface};
use crate::ui::widget_helpers::*;
use gtk::prelude::*;
use gtk::{glib, Box, Label, Orientation, Window};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

struct Hold {
    holder: Box,
}

thread_local! {
    static HOLD: RefCell<Option<Hold>> = const { RefCell::new(None) };
}

pub fn build(st: &Arc<ShellState>, app: &gtk::Application) {
    let win = Window::builder()
        .application(app)
        .title("GlyphOS Widgets")
        .build();
    let cfg = st.config.read().unwrap().widgets.clone();
    let pos = cfg.position;

    let anchors = if pos.is_left() {
        vec![Edge::Left]
    } else {
        vec![Edge::Right]
    };
    let vertical = if pos.is_bottom() {
        Edge::Bottom
    } else {
        Edge::Top
    };
    glass_layer(
        &win,
        Layer::Bottom,
        KeyboardMode::None,
        &[vertical, anchors[0]],
        &[(vertical, cfg.margin as i32)],
        0,
        "glyphos-widgets",
    );
    win.add_css_class("glyph-root");
    win.add_css_class("widget-layer");

    let holder = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(12)
        .build();
    holder.set_width_request(cfg.width as i32);
    win.set_child(Some(&holder));
    if cfg.enabled {
        win.present();
    }

    HOLD.with(|h| {
        *h.borrow_mut() = Some(Hold {
            holder: holder.clone(),
        })
    });
    layout::track(Surface::Widgets, &win);
    refresh(st);
}

/// Rebuild the card stack after a live config edit (clock/system switches,
/// width). The surface itself is re-anchored by `layout::apply`.
pub fn refresh(st: &Arc<ShellState>) {
    let cfg = st.config.read().unwrap().widgets.clone();
    HOLD.with(|h| {
        let borrowed = h.borrow();
        let Some(hold) = borrowed.as_ref() else {
            return;
        };
        hold.holder.set_width_request(cfg.width as i32);
        while let Some(child) = hold.holder.first_child() {
            child.unparent();
        }
        if !cfg.enabled {
            return;
        }
        if cfg.clock {
            hold.holder.append(&clock_card());
        }
        if cfg.system {
            hold.holder.append(&system_card(st));
        }
        if !cfg.clock && !cfg.system {
            hold.holder.append(&empty_card());
        }
    });
}

fn empty_card() -> Box {
    let card = card_shell("WIDGETS");
    card.append(&ui_label(
        "No widgets enabled.\nEdit [widgets] in glyphos.toml.",
        "small dim",
    ));
    card
}

fn card_shell(kicker: &str) -> Box {
    let card = Box::builder()
        .orientation(Orientation::Vertical)
        .spacing(8)
        .css_classes(cls(&["widget-card"]))
        .build();
    card.append(&ui_label(&kicker.to_uppercase(), "widget-kicker"));
    card
}

// ---------------------------------------------------------------- clock
fn clock_card() -> Box {
    let card = card_shell("GLYPH · LOCAL");
    let clock = Label::builder()
        .css_classes(cls(&["ndot", "widget-clock", "ink"]))
        .halign(gtk::Align::Start)
        .build();
    card.append(&clock);

    let meta = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(8)
        .build();
    let date = ui_label("", "widget-date");
    date.set_hexpand(true);
    let seconds = ui_label(":00", "mono accent");
    meta.append(&date);
    meta.append(&seconds);
    card.append(&meta);

    let (meter_box, meter) = DotMeter::row(24);
    meter_box.set_margin_top(2);
    card.append(&meter_box);

    let weak = card.downgrade();
    let clock_c = clock.clone();
    let date_c = date.clone();
    let seconds_c = seconds.clone();
    let update = move || {
        if weak.upgrade().is_none() {
            return glib::ControlFlow::Break;
        }
        use chrono::Timelike;
        let now = chrono::Local::now();
        clock_c.set_text(&now.format("%H:%M").to_string());
        date_c.set_text(&now.format("%a %d %b %Y").to_string().to_uppercase());
        seconds_c.set_text(&format!(":{:02}", now.second()));
        meter.set_index(now.hour() as usize);
        glib::ControlFlow::Continue
    };
    update();
    glib::timeout_add_local(std::time::Duration::from_millis(1000), update);
    card
}

// ---------------------------------------------------------------- system
fn system_card(st: &Arc<ShellState>) -> Box {
    let card = card_shell("SYSTEM · LIVE");
    let (cpu_row, cpu_meter, cpu_value) = meter_row("CPU");
    let (mem_row, mem_meter, mem_value) = meter_row("MEM");
    card.append(&cpu_row);
    card.append(&mem_row);

    let rule = Box::builder().css_classes(cls(&["widget-rule"])).build();
    card.append(&rule);

    let footer = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(8)
        .build();
    let load = ui_label("LOAD --", "widget-readout");
    load.set_hexpand(true);
    let battery = ui_label("", "widget-readout");
    footer.append(&load);
    footer.append(&battery);
    card.append(&footer);

    let mut monitor = glyph_system::sysmon::Monitor::new();
    let weak = card.downgrade();
    let load_c = load.clone();
    let battery_c = battery.clone();
    let mut snap_cache = glyph_system::events::snap_cache()
        .read()
        .map(|s| s.clone())
        .unwrap_or_default();
    let mut update = move || {
        if weak.upgrade().is_none() {
            return glib::ControlFlow::Break;
        }
        let sample = monitor.sample();
        if sample.cpu_ready {
            cpu_meter.set_fraction(sample.cpu_percent / 100.0);
            cpu_value.set_text(&format!("{:>3.0}%", sample.cpu_percent));
        } else {
            cpu_meter.set_fraction(0.0);
            cpu_value.set_text(" --");
        }
        mem_meter.set_fraction(sample.mem_percent / 100.0);
        mem_value.set_text(&format!("{:>3.0}%", sample.mem_percent));
        load_c.set_text(&format!("LOAD {:.2}", sample.load1));

        // Battery is refreshed by the shared system poller; read its cache.
        if let Ok(snap) = glyph_system::events::snap_cache().read() {
            snap_cache = snap.clone();
        }
        if snap_cache.battery.available {
            battery_c.set_text(&format!("BAT {:>3}%", snap_cache.battery.percent));
        } else {
            battery_c.set_text("");
        }
        glib::ControlFlow::Continue
    };
    update();
    glib::timeout_add_local(std::time::Duration::from_millis(1000), update);

    // Keep the ShellState alive for future widget types (media, weather
    // provider) without faking a data source today.
    let _ = st;
    card
}

fn meter_row(name: &str) -> (Box, DotMeter, Label) {
    let row = Box::builder()
        .orientation(Orientation::Horizontal)
        .spacing(8)
        .build();
    let label = ui_label(name, "widget-readout");
    label.set_width_chars(3);
    let (meter_box, meter) = DotMeter::row(14);
    meter_box.set_hexpand(true);
    meter_box.set_halign(gtk::Align::Fill);
    let value = ui_label(" --", "widget-readout");
    value.set_width_chars(5);
    value.set_xalign(1.0);
    row.append(&label);
    row.append(&meter_box);
    row.append(&value);
    (row, meter, value)
}

// ---------------------------------------------------------------- dot meter
/// A row of square dots. `set_fraction` lights whole dots; the last lit dot
/// turns signature red above 85%, so a full bar reads as a warning.
#[derive(Clone)]
struct DotMeter {
    segments: Rc<Vec<Box>>,
}

impl DotMeter {
    fn row(count: usize) -> (Box, Self) {
        let row = Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(3)
            .css_classes(cls(&["dot-meter"]))
            .build();
        let mut segments = Vec::with_capacity(count);
        for _ in 0..count {
            let dot = Box::builder()
                .css_classes(cls(&["dot-meter-seg", "dim"]))
                .build();
            row.append(&dot);
            segments.push(dot);
        }
        (
            row,
            Self {
                segments: Rc::new(segments),
            },
        )
    }

    fn set_fraction(&self, fraction: f32) {
        let n = self.segments.len();
        let lit = (fraction.clamp(0.0, 1.0) * n as f32).round() as usize;
        for (index, dot) in self.segments.iter().enumerate() {
            clear_state(dot);
            if index < lit {
                if fraction >= 0.85 && index + 1 == lit {
                    dot.add_css_class("hot");
                } else {
                    dot.add_css_class("on");
                }
            } else {
                dot.add_css_class("dim");
            }
        }
    }

    fn set_index(&self, index: usize) {
        for (i, dot) in self.segments.iter().enumerate() {
            clear_state(dot);
            if i == index {
                dot.add_css_class("hot");
            } else if i < index {
                dot.add_css_class("on");
            } else {
                dot.add_css_class("dim");
            }
        }
    }
}

fn clear_state(dot: &Box) {
    dot.remove_css_class("on");
    dot.remove_css_class("hot");
    dot.remove_css_class("dim");
}
