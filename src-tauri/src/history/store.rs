//! `runs.json` in pulse's app data folder: the 25 newest runs, newest first.

use std::fs;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use super::Run;

const FILE: &str = "runs.json";
const KEEP: usize = 25;

pub fn list(app: &AppHandle) -> Vec<Run> {
    file(app)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn add(app: &AppHandle, run: Run) -> Result<(), String> {
    let mut runs = list(app);
    runs.insert(0, run);
    runs.truncate(KEEP);
    save(app, &runs)
}

pub fn clear(app: &AppHandle) -> Result<(), String> {
    save(app, &[])
}

fn save(app: &AppHandle, runs: &[Run]) -> Result<(), String> {
    let path = file(app).ok_or("Pulse has no app data folder.")?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(runs).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| format!("Could not save the run: {e}"))
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join(FILE))
}
