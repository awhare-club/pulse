//! Whole-window previews of each screen with sample data. `cargo test screens -- --ignored`
//! writes them to target/screens.

use std::path::PathBuf;

use super::header::{self, Tab};
use crate::benchmark::{Bench, test_view};
use crate::history::{History, Run, history_view};
use crate::link::Link;
use crate::ui::preview::render;

const WINDOW: [f32; 2] = [1040.0, 720.0];
const NOW: u64 = 1_797_984_000_000;

fn history(runs: Vec<Run>) -> History {
    History { runs, open: None, confirming: false, error: None }
}

#[test]
#[ignore = "writes PNGs; run on demand"]
fn screens_setup() {
    let mut link = Link::offline(Some(PathBuf::from(r"C:\Tools\MemProcFS")));
    let (mut bench, history) = (Bench::default(), history(vec![]));
    render("setup", WINDOW, move |ui| {
        header::show(ui, &mut Tab::Test, &link);
        test_view::layout(ui, &mut link, &mut bench, &history, false);
    });
}

#[test]
#[ignore = "writes PNGs; run on demand"]
fn screens_results() {
    let runs = vec![Run::sample(NOW, 1.0), Run::sample(NOW - 3_600_000, 0.93)];
    let mut link = Link::offline(None);
    let mut bench = Bench::showing(runs[0].clone());
    let history = history(runs);
    render("results", WINDOW, move |ui| {
        header::show(ui, &mut Tab::Test, &link);
        test_view::layout(ui, &mut link, &mut bench, &history, true);
    });
}

#[test]
#[ignore = "writes PNGs; run on demand"]
fn screens_history() {
    let link = Link::offline(None);
    let mut history = history((0..4).map(|i| Run::sample(NOW - i * 86_400_000, 1.0 - i as f64 * 0.04)).collect());
    render("history", WINDOW, move |ui| {
        header::show(ui, &mut Tab::History, &link);
        history_view::show(ui, &mut history);
    });
}
