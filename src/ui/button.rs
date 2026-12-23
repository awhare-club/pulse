//! Buttons. Primary is the one action that matters on screen; quiet is everything else.

use egui::{Button, Response, RichText, vec2};

use super::palette;

pub fn primary(ui: &mut egui::Ui, text: &str, enabled: bool, width: f32) -> Response {
    let button =
        Button::new(RichText::new(text).color(palette::BG).strong()).fill(palette::TEXT).stroke(egui::Stroke::NONE);
    ui.add_enabled_ui(enabled, |ui| sized(ui, button, width)).inner.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn quiet(ui: &mut egui::Ui, text: &str, width: f32) -> Response {
    sized(ui, Button::new(text), width).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A fixed width centres the label; width 0 fits the label.
fn sized(ui: &mut egui::Ui, button: Button<'_>, width: f32) -> Response {
    if width > 0.0 { ui.add_sized(vec2(width, 36.0), button) } else { ui.add(button.min_size(vec2(0.0, 36.0))) }
}
