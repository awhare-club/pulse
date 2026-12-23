//! Benchmark commands for the interface.

use tauri::{AppHandle, State};

use super::BenchState;
use super::plan::Plan;
use crate::link::LinkState;

#[tauri::command]
pub fn benchmark_start(
    app: AppHandle,
    link: State<'_, LinkState>,
    bench: State<'_, BenchState>,
    plan: Plan,
) -> Result<(), String> {
    plan.check()?;
    let session = link.current().ok_or("Connect to the DMA device first.")?;
    bench.start(app, session, plan)
}

#[tauri::command]
pub fn benchmark_stop(bench: State<'_, BenchState>) {
    bench.stop();
}
