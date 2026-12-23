//! A raised panel: the forum's block, with a hairline and 8 px corners.

use egui::{Frame, Margin, Stroke};

use super::palette;

pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    Frame::new()
        .fill(palette::PANEL)
        .stroke(Stroke::new(1.0, palette::LINE))
        .corner_radius(8)
        .inner_margin(Margin::symmetric(24, 20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}
