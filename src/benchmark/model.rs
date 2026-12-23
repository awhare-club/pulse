//! The plan, a test in flight, and the last one that finished. Lives in the app, not a tab, so a run
//! keeps going and stays visible while the member looks at History.

use std::sync::Arc;

use super::events::{Event, Progress};
use super::plan::Plan;
use super::presets;
use super::runner::Running;
use crate::history::Run;
use crate::link::Session;

pub struct Bench {
    pub plan: Plan,
    pub progress: Option<Progress>,
    pub last_run: Option<Run>,
    pub error: Option<String>,
    running: Option<Running>,
}

impl Default for Bench {
    fn default() -> Self {
        Bench { plan: presets::default_plan(), progress: None, last_run: None, error: None, running: None }
    }
}

impl Bench {
    #[cfg(test)]
    pub fn showing(run: Run) -> Bench {
        Bench { last_run: Some(run), ..Bench::default() }
    }

    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// The sizes of the test in flight.
    pub fn running_sizes(&self) -> Option<&[u32]> {
        self.running.as_ref().map(|r| r.sizes.as_slice())
    }

    pub fn start(&mut self, session: Arc<Session>, ctx: &egui::Context) {
        if self.running.is_some() {
            return;
        }
        self.error = None;
        self.progress = None;
        match Running::start(session, self.plan.clone(), ctx.clone()) {
            Ok(running) => self.running = Some(running),
            Err(message) => self.error = Some(message),
        }
    }

    pub fn stop(&self) {
        if let Some(running) = &self.running {
            running.stop();
        }
    }

    /// Takes the worker's news. True when a run ended, so history can reload.
    pub fn poll(&mut self) -> bool {
        let mut ended = false;
        while let Some(event) = self.running.as_ref().and_then(Running::next_event) {
            ended |= self.apply(event);
        }
        ended
    }

    /// Stops a running test and waits for it, before the device closes. True when a run ended.
    pub fn stop_and_wait(&mut self) -> bool {
        let Some(running) = self.running.take() else {
            return false;
        };
        running.finish().into_iter().fold(false, |ended, event| self.apply(event) | ended)
    }

    fn apply(&mut self, event: Event) -> bool {
        match event {
            Event::Progress(progress) => {
                self.progress = Some(progress);
                false
            }
            Event::Done(done) => {
                self.running = None;
                self.progress = None;
                self.error = done.error.or_else(|| {
                    (done.stopped && done.run.is_none()).then(|| "Stopped before the first size finished.".into())
                });
                if done.run.is_some() {
                    self.last_run = done.run;
                }
                true
            }
        }
    }
}
