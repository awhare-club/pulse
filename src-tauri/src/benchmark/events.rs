//! What the test sends the interface while it runs.

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::history::Run;

const PROGRESS: &str = "benchmark://progress";
const DONE: &str = "benchmark://done";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub step: usize,
    pub steps: usize,
    pub size: u32,
    pub elapsed_ms: u64,
    pub total_ms: u64,
    pub mib_per_s: f64,
    pub finished: Vec<crate::benchmark::SizeResult>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Done {
    /// None when stopped before any size finished
    pub run: Option<Run>,
    pub stopped: bool,
    pub error: Option<String>,
}

pub fn progress(app: &AppHandle, progress: Progress) {
    let _ = app.emit(PROGRESS, progress);
}

pub fn done(app: &AppHandle, done: Done) {
    let _ = app.emit(DONE, done);
}
