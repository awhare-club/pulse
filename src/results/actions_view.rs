//! Copy and Export for one run, with a short note that names what happened. Laid out right to left.

use egui::{Id, RichText};

use super::{export::export, summary::summary};
use crate::history::Run;
use crate::ui::{button, palette};

const NOTE_SECONDS: f64 = 2.0;

pub fn show(ui: &mut egui::Ui, run: &Run) {
    let id = Id::unique("pulse-note");
    let now = ui.input(|i| i.time);

    if button::quiet(ui, "Export", 0.0).clicked() {
        match export(run) {
            Some(Ok(())) => note(ui, id, "Exported", now),
            Some(Err(message)) => note(ui, id, &message, now),
            None => {}
        }
    }
    if button::quiet(ui, "Copy", 0.0).clicked() {
        ui.ctx().copy_text(summary(run));
        note(ui, id, "Copied", now);
    }

    let shown: Option<(String, f64)> = ui.data(|d| d.get_temp(id));
    if let Some((text, at)) = shown.filter(|(_, at)| now - at < NOTE_SECONDS) {
        ui.label(RichText::new(text).color(palette::TEXT_2).size(13.0));
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(NOTE_SECONDS - (now - at)));
    }
}

fn note(ui: &egui::Ui, id: Id, text: &str, now: f64) {
    ui.data_mut(|d| d.insert_temp(id, (text.to_owned(), now)));
}
