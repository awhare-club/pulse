//! Runs a plan on its own thread, one size after another, and keeps the run when it ends.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use tauri::AppHandle;

use super::events::{self, Done, Progress};
use super::measure::measure;
use super::plan::Plan;
use super::result::SizeResult;
use crate::history::{self, Run};
use crate::link::Session;

struct Running {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<()>,
}

#[derive(Default)]
pub struct BenchState {
    running: Mutex<Option<Running>>,
}

impl BenchState {
    pub fn start(&self, app: AppHandle, session: Arc<Session>, plan: Plan) -> Result<(), String> {
        let mut running = self.running.lock().expect("bench state poisoned");
        if running.as_ref().is_some_and(|r| !r.thread.is_finished()) {
            return Err("A test is already running.".into());
        }
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = std::thread::Builder::new()
            .name("pulse-benchmark".into())
            .spawn(move || run(&app, &session, &plan, &flag))
            .map_err(|e| e.to_string())?;
        *running = Some(Running { stop, thread });
        Ok(())
    }

    pub fn stop(&self) {
        if let Some(running) = self.running.lock().expect("bench state poisoned").as_ref() {
            running.stop.store(true, Ordering::Relaxed);
        }
    }

    /// Stops a running test and waits for its thread, before the device closes.
    pub fn stop_and_wait(&self) {
        if let Some(running) = self.running.lock().expect("bench state poisoned").take() {
            running.stop.store(true, Ordering::Relaxed);
            let _ = running.thread.join();
        }
    }
}

fn run(app: &AppHandle, session: &Session, plan: &Plan, stop: &AtomicBool) {
    let started_at = history::now_ms();
    let length = Duration::from_secs(u64::from(plan.seconds_per_size));
    let mut finished: Vec<SizeResult> = Vec::new();
    let mut error = None;
    for (step, &size) in plan.sizes.iter().enumerate() {
        let report = |tick: super::measure::Tick| {
            events::progress(
                app,
                Progress {
                    step,
                    steps: plan.sizes.len(),
                    size,
                    elapsed_ms: tick.elapsed.as_millis() as u64,
                    total_ms: length.as_millis() as u64,
                    mib_per_s: tick.mib_per_s,
                    finished: finished.clone(),
                },
            );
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
        && let Err(message) = history::add(app, run.clone())
    {
        error.get_or_insert(message);
    }
    events::done(
        app,
        Done {
            run,
            stopped,
            error,
        },
    );
}
