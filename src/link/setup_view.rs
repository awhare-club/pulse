//! Shown until the card is connected: where MemProcFS is, which device, and Connect.

use egui::{Align, Frame, Layout, Margin, RichText, Stroke, TextEdit};

use super::Link;
use crate::ui::{button, card, palette, theme};

const WIDTH: f32 = 480.0;

pub fn show(ui: &mut egui::Ui, link: &mut Link) {
    ui.add_space(((ui.available_height() - 360.0) / 2.0).max(24.0));
    ui.vertical_centered(|ui| {
        ui.set_max_width(WIDTH);
        card::card(ui, |ui| ui.with_layout(Layout::top_down(Align::Min), |ui| form(ui, link)));
    });
}

fn form(ui: &mut egui::Ui, link: &mut Link) {
    ui.spacing_mut().item_spacing.y = 6.0;
    ui.label(theme::semibold("Connect the DMA card", 20.0, palette::TEXT));
    let lead = "Pulse reads the gaming PC's RAM through MemProcFS. It never writes to it.";
    ui.label(RichText::new(lead).color(palette::TEXT_2));
    ui.add_space(14.0);

    label(ui, "MemProcFS folder");
    ui.horizontal(|ui| {
        let (text, color) = match &link.library {
            Some(folder) => (folder.display().to_string(), palette::TEXT),
            None => ("No folder with vmm.dll yet".to_owned(), palette::TEXT_3),
        };
        let width = ui.available_width() - 96.0;
        Frame::new()
            .stroke(Stroke::new(1.0, palette::LINE))
            .corner_radius(6)
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(width - 26.0);
                ui.add(egui::Label::new(RichText::new(text).color(color)).truncate());
            });
        if button::quiet(ui, "Choose", 88.0).clicked() {
            link.choose_library();
        }
    });
    ui.add_space(14.0);

    label(ui, "Device");
    let input = TextEdit::singleline(&mut link.device)
        .hint_text("fpga")
        .desired_width(f32::INFINITY)
        .margin(Margin::symmetric(12, 9));
    let enter = ui.add(input).lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    ui.add_space(14.0);

    if let Some(error) = &link.error {
        ui.label(RichText::new(error).color(palette::DANGER).size(13.0));
        ui.add_space(8.0);
    }

    let ready = link.library.is_some() && !link.is_connecting();
    let text = if link.is_connecting() { "Connecting" } else { "Connect" };
    let clicked = button::primary(ui, text, ready, ui.available_width()).clicked();
    if ready && (clicked || enter) {
        link.connect(ui.ctx());
    }
}

fn label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).color(palette::TEXT_2).size(13.0));
}
