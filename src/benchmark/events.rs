//! What the worker thread tells the window while a test runs.

use std::time::Duration;

use super::result::SizeResult;
use crate::history::Run;

pub enum Event {
    Progress(Progress),
    Done(Done),
}

#[derive(Clone)]
pub struct Progress {
    pub step: usize,
    pub steps: usize,
    pub size: u32,
    pub elapsed: Duration,
    pub total: Duration,
    /// throughput over the last moment, not the size's average
    pub mib_per_s: f64,
    pub finished: Vec<SizeResult>,
}

pub struct Done {
    /// None when stopped before any size finished
    pub run: Option<Run>,
    pub stopped: bool,
    pub error: Option<String>,
}
