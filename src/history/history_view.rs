//! The History tab: past runs on the left, the open one on the right.

use egui::{Align2, Frame, Margin, RichText, ScrollArea, Sense, Stroke, StrokeKind, pos2, vec2};

use super::{History, Run};
use crate::results::{actions_view, chart_view, compare, format, table_view};
use crate::ui::{button, card::card, palette, theme};

pub fn show(ui: &mut egui::Ui, history: &mut History) {
    let main = Frame::new().fill(palette::BG).inner_margin(Margin::same(24));
    if history.runs.is_empty() {
        egui::CentralPanel::default().frame(main).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(24.0);
                let text = "Finished tests show up here, so you can compare cables, ports and firmware.";
                ui.label(RichText::new(text).color(palette::TEXT_2));
            });
        });
        return;
    }

    let side = Frame::new().fill(palette::BG).inner_margin(16);
    egui::Panel::left("runs").exact_size(280.0).resizable(false).frame(side).show(ui, |ui| list(ui, history));

    let Some(run) = history.current().cloned() else {
        return;
    };
    egui::CentralPanel::default().frame(main).show(ui, |ui| {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| detail(ui, &run, &history.runs));
    });
}

fn list(ui: &mut egui::Ui, history: &mut History) {
    let current = history.current().map(|r| r.id.clone());
    ui.spacing_mut().item_spacing.y = 2.0;
    for run in &history.runs {
        if item(ui, run, current.as_ref() == Some(&run.id)) {
            history.open = Some(run.id.clone());
        }
    }
    ui.add_space(14.0);
    let text = if history.confirming { "Click again to clear" } else { "Clear history" };
    let response = button::quiet(ui, text, ui.available_width());
    if response.clicked() {
        history.clear();
    } else if history.confirming && ui.input(|i| i.pointer.any_click()) && !response.hovered() {
        history.confirming = false;
    }
    if let Some(error) = &history.error {
        ui.label(RichText::new(error).color(palette::DANGER).size(13.0));
    }
}

/// One run in the list; true when clicked.
fn item(ui: &mut egui::Ui, run: &Run, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
    let name = format::date(run.started_at);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, selected, &name));
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 6, palette::RAISED);
        painter.rect_stroke(rect, 6, Stroke::new(1.0, palette::LINE), StrokeKind::Inside);
    }
    let date_color = if response.hovered() { palette::ACCENT } else { palette::TEXT };
    painter.text(
        pos2(rect.left() + 12.0, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        format::date(run.started_at),
        theme::body(15.0),
        date_color,
    );
    let best = run.results.iter().map(|r| r.mib_per_s).fold(0.0, f64::max);
    let meta = format!("{}, best {} MiB/s", run.device, format::rate(best));
    painter.text(
        pos2(rect.left() + 12.0, rect.top() + 36.0),
        Align2::LEFT_CENTER,
        meta,
        theme::body(13.0),
        palette::TEXT_2,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn detail(ui: &mut egui::Ui, run: &Run, runs: &[Run]) {
    ui.spacing_mut().item_spacing.y = 16.0;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(theme::semibold(&format::date(run.started_at), 20.0, palette::TEXT));
            let stopped = if run.stopped { ", stopped early" } else { "" };
            let sub = format!(
                "{}, {} RAM, {} s per size{stopped}",
                run.device,
                format::bytes(run.ram_bytes),
                run.seconds_per_size
            );
            ui.label(RichText::new(sub).color(palette::TEXT_2));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| actions_view::show(ui, run));
    });
    let sizes: Vec<u32> = run.results.iter().map(|r| r.size).collect();
    card(ui, |ui| chart_view::show(ui, &sizes, &run.results, None));
    card(ui, |ui| table_view::show(ui, &run.results, &compare::changes(run, runs)));
}
