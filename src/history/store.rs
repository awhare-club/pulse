//! `runs.json` in pulse's data folder: the 25 newest runs, newest first.

use std::fs;
use std::path::PathBuf;

use super::Run;
use crate::app::data_dir;

const FILE: &str = "runs.json";
const KEEP: usize = 25;

pub fn list() -> Vec<Run> {
    file()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn add(run: Run) -> Result<(), String> {
    let mut runs = list();
    runs.insert(0, run);
    runs.truncate(KEEP);
    save(&runs)
}

pub fn clear() -> Result<(), String> {
    save(&[])
}

fn save(runs: &[Run]) -> Result<(), String> {
    let path = file().ok_or("Pulse has no data folder (APPDATA is not set).")?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(runs).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| format!("Could not save the run: {e}"))
}

fn file() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join(FILE))
}
