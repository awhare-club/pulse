//! Runs a plan on its own thread, one size after another, and keeps the run when it ends.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::Duration;

use super::events::{Done, Event, Progress};
use super::measure::{Tick, measure};
use super::plan::Plan;
use super::result::SizeResult;
use crate::history::{self, Run};
use crate::link::Session;

pub struct Running {
    pub sizes: Vec<u32>,
    stop: Arc<AtomicBool>,
    events: Receiver<Event>,
    thread: Option<JoinHandle<()>>,
}

impl Running {
    pub fn start(session: Arc<Session>, plan: Plan, ctx: egui::Context) -> Result<Running, String> {
        plan.check()?;
        let stop = Arc::new(AtomicBool::new(false));
        let (send, events) = channel();
        let sizes = plan.sizes.clone();
        let flag = stop.clone();
        let thread = std::thread::Builder::new()
            .name("pulse-benchmark".into())
            .spawn(move || run(&session, &plan, &flag, &send, &ctx))
            .map_err(|e| e.to_string())?;
        Ok(Running { sizes, stop, events, thread: Some(thread) })
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    pub fn next_event(&self) -> Option<Event> {
        self.events.try_recv().ok()
    }

    /// Stops and waits for the thread, so the device can close; returns what it sent meanwhile.
    pub fn finish(mut self) -> Vec<Event> {
        self.stop();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        self.events.try_iter().collect()
    }
}

fn run(session: &Session, plan: &Plan, stop: &AtomicBool, send: &Sender<Event>, ctx: &egui::Context) {
    let tell = |event: Event| {
        let _ = send.send(event);
        ctx.request_repaint();
    };
    let started_at = history::now_ms();
    let length = Duration::from_secs(u64::from(plan.seconds_per_size));
    let mut finished: Vec<SizeResult> = Vec::new();
    let mut error = None;
    for (step, &size) in plan.sizes.iter().enumerate() {
        let report = |tick: Tick| {
            tell(Event::Progress(Progress {
                step,
                steps: plan.sizes.len(),
                size,
                elapsed: tick.elapsed,
                total: length,
                mib_per_s: tick.mib_per_s,
                finished: finished.clone(),
            }));
        };
        match measure(session, size, length, stop, report) {
            Ok(Some(result)) => finished.push(result),
            Ok(None) => break,
            Err(message) => {
                error = Some(message);
                break;
            }
        }
    }
    let stopped = stop.load(Ordering::Relaxed);
    let run = (!finished.is_empty()).then(|| Run {
        id: started_at.to_string(),
        started_at,
        device: session.device.clone(),
        ram_bytes: session.ram_bytes(),
        seconds_per_size: plan.seconds_per_size,
        stopped,
        results: finished,
    });
    if let Some(run) = &run
        && let Err(message) = history::add(run.clone())
    {
        error.get_or_insert(message);
    }
    tell(Event::Done(Done { run, stopped, error }));
}
