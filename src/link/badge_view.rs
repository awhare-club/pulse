//! The header's right side: is the card connected, to what, and a way out. Laid out right to left.

use egui::{RichText, Sense, vec2};

use super::Link;
use crate::results::format;
use crate::ui::{button, palette};

/// True when the member clicked Disconnect.
pub fn show(ui: &mut egui::Ui, link: &Link) -> bool {
    let mut disconnect = false;
    match &link.session {
        Some(session) => {
            disconnect = button::quiet(ui, "Disconnect", 0.0).clicked();
            ui.add_space(4.0);
            ui.label(RichText::new(format!("{} RAM", format::bytes(session.ram_bytes()))).color(palette::TEXT_2));
            ui.label(&session.device);
            dot(ui, palette::ACCENT);
        }
        None => {
            let text = if link.is_connecting() { "Connecting" } else { "Not connected" };
            ui.label(RichText::new(text).color(palette::TEXT_2));
            dot(ui, palette::TEXT_3);
        }
    }
    disconnect
}

fn dot(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
}
