//! A preview of a test in flight: the live meter over a half-filled chart.

use std::time::Duration;

use super::events::Progress;
use super::{SizeResult, meter_view};
use crate::history::Run;
use crate::results::chart_view;
use crate::ui::{card::card, palette, preview::render};

#[test]
#[ignore = "writes PNGs; run on demand"]
fn screens_live() {
    let finished: Vec<SizeResult> = Run::sample(0, 1.0).results.into_iter().take(2).collect();
    let progress = Progress {
        step: 2,
        steps: 5,
        size: 65536,
        elapsed: Duration::from_millis(3600),
        total: Duration::from_secs(6),
        mib_per_s: 351.7,
        finished: finished.clone(),
    };
    let sizes = [4096, 16384, 65536, 262144, 1048576];
    render("live", [760.0, 420.0], move |ui| {
        let frame = egui::Frame::new().fill(palette::BG).inner_margin(24);
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 16.0;
            meter_view::show(ui, Some(&progress));
            card(ui, |ui| chart_view::show(ui, &sizes, &finished, Some((65536, 351.7))));
        });
    });
}
