//! The app's state, one model per domain, and what runs each frame.

use std::time::Duration;

use super::header::{self, Tab};
use crate::benchmark::{Bench, test_view};
use crate::history::{History, history_view};
use crate::link::Link;

pub struct Pulse {
    tab: Tab,
    link: Link,
    bench: Bench,
    history: History,
}

impl Pulse {
    pub fn new() -> Pulse {
        Pulse { tab: Tab::Test, link: Link::load(), bench: Bench::default(), history: History::load() }
    }
}

impl eframe::App for Pulse {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.link.poll();
        if self.bench.poll() {
            self.history.reload();
        }
        if self.link.is_connecting() || self.bench.is_running() {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }

        if header::show(ui, &mut self.tab, &self.link) {
            if self.bench.stop_and_wait() {
                self.history.reload();
            }
            self.link.disconnect();
        }
        match self.tab {
            Tab::Test => test_view::show(ui, &mut self.link, &mut self.bench, &self.history),
            Tab::History => history_view::show(ui, &mut self.history),
        }
    }
}
