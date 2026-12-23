//! The left panel: what to read and for how long, and the one button that starts or stops it.

use egui::{Layout, RichText, Slider};

use super::Bench;
use super::presets::{PRESETS, SIZE_OPTIONS};
use crate::results::format;
use crate::ui::{button, palette, tile::tile};

/// What the member asked for this frame.
pub enum Ask {
    Start,
    Stop,
}

pub fn show(ui: &mut egui::Ui, bench: &mut Bench, can_start: bool) -> Option<Ask> {
    let running = bench.is_running();
    let plan = &mut bench.plan;
    let width = ui.available_width();

    label(ui, "Preset");
    egui::Frame::new().stroke(egui::Stroke::new(1.0, palette::LINE)).corner_radius(6).inner_margin(4).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.horizontal(|ui| {
            let each = (width - 8.0 - 8.0) / 3.0;
            for preset in &PRESETS {
                let candidate = (preset.plan)();
                if tile(ui, preset.label, *plan == candidate, !running, each, false).clicked() {
                    *plan = candidate;
                }
            }
        });
    });
    ui.add_space(16.0);

    label(ui, "Read sizes");
    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
    let each = (width - 12.0) / 3.0;
    for row in SIZE_OPTIONS.chunks(3) {
        ui.horizontal(|ui| {
            for &size in row {
                let on = plan.sizes.contains(&size);
                let last = on && plan.sizes.len() == 1;
                if tile(ui, &format::bytes(u64::from(size)), on, !running && !last, each, true).clicked() {
                    if on {
                        plan.sizes.retain(|&s| s != size);
                    } else {
                        plan.sizes.push(size);
                        plan.sizes.sort_unstable();
                    }
                }
            }
        });
    }
    ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
    ui.add_space(16.0);

    let time_label = ui.horizontal(|ui| {
        let time_label = label(ui, "Time per size");
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(format!("{} s", plan.seconds_per_size)).size(13.0));
        });
        time_label
    });
    ui.spacing_mut().slider_width = width;
    ui.scope(|ui| {
        // the knob scales with the control height; 16 px reads as a knob, 36 as a block
        ui.spacing_mut().interact_size.y = 16.0;
        ui.add_enabled(!running, Slider::new(&mut plan.seconds_per_size, 1..=60).show_value(false))
            .labelled_by(time_label.inner.id);
    });

    let total = plan.total_seconds().round();
    let mut ask = None;
    ui.with_layout(Layout::bottom_up(egui::Align::Min), |ui| {
        if running {
            if button::quiet(ui, "Stop", width).clicked() {
                ask = Some(Ask::Stop);
            }
        } else if button::primary(ui, "Start test", can_start, width).clicked() {
            ask = Some(Ask::Start);
        }
        ui.label(RichText::new(format!("About {total} s")).color(palette::TEXT_3).size(13.0));
    });
    ask
}

fn label(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(RichText::new(text).color(palette::TEXT_2).size(13.0))
}
