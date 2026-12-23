//! The Test tab: the plan on the left; on the right, connect first, then the live run and its result.

use egui::{Frame, Margin, RichText, ScrollArea};

use super::plan_view::{self, Ask};
use super::{Bench, meter_view};
use crate::history::History;
use crate::link::{Link, setup_view};
use crate::results::{actions_view, chart_view, compare, table_view};
use crate::ui::{card::card, palette, theme};

pub fn show(ui: &mut egui::Ui, link: &mut Link, bench: &mut Bench, history: &History) {
    let connected = link.session.is_some();
    layout(ui, link, bench, history, connected);
}

/// The tab for a given link state; previews pass `connected` without a real device.
pub fn layout(ui: &mut egui::Ui, link: &mut Link, bench: &mut Bench, history: &History, connected: bool) {
    let side = Frame::new().fill(palette::BG).inner_margin(24);
    egui::Panel::left("plan").exact_size(280.0).resizable(false).frame(side).show(ui, |ui| {
        match plan_view::show(ui, bench, connected) {
            Some(Ask::Start) => {
                if let Some(session) = link.session.clone() {
                    bench.start(session, ui.ctx());
                }
            }
            Some(Ask::Stop) => bench.stop(),
            None => {}
        }
    });

    let main = Frame::new().fill(palette::BG).inner_margin(Margin::same(24));
    egui::CentralPanel::default().frame(main).show(ui, |ui| {
        if !connected && !bench.is_running() {
            setup_view::show(ui, link);
            return;
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| results(ui, bench, history));
    });
}

fn results(ui: &mut egui::Ui, bench: &Bench, history: &History) {
    ui.spacing_mut().item_spacing.y = 16.0;
    if bench.is_running() {
        meter_view::show(ui, bench.progress.as_ref());
    }
    if let Some(error) = &bench.error {
        ui.label(RichText::new(error).color(palette::DANGER).size(13.0));
    }

    let run = bench.last_run.as_ref().filter(|_| !bench.is_running());
    let (sizes, finished, live) = match (bench.running_sizes(), run) {
        (Some(sizes), _) => (
            sizes.to_vec(),
            bench.progress.as_ref().map(|p| p.finished.clone()).unwrap_or_default(),
            bench.progress.as_ref().map(|p| (p.size, p.mib_per_s)),
        ),
        (None, Some(run)) => (run.results.iter().map(|r| r.size).collect(), run.results.clone(), None),
        (None, None) => (bench.plan.sizes.clone(), Vec::new(), None),
    };
    card(ui, |ui| chart_view::show(ui, &sizes, &finished, live));

    match run {
        Some(run) => {
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    let title = if run.stopped { "Last run, stopped early" } else { "Last run" };
                    ui.label(theme::semibold(title, 17.0, palette::TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| actions_view::show(ui, run));
                });
                table_view::show(ui, &run.results, &compare::changes(run, &history.runs));
            });
        }
        None if !bench.is_running() => {
            ui.label(RichText::new("Start a test to fill the chart, one bar per read size.").color(palette::TEXT_2));
        }
        None => {}
    }
}
