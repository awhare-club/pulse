//! Report commands for the interface.

use std::path::PathBuf;

use serde::Deserialize;

use super::csv;
use crate::history::Run;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Json,
    Csv,
}

#[tauri::command]
pub fn report_save(path: String, format: Format, run: Run) -> Result<(), String> {
    let text = match format {
        Format::Json => serde_json::to_string_pretty(&run).map_err(|e| e.to_string())?,
        Format::Csv => csv::write(&run),
    };
    std::fs::write(PathBuf::from(&path), text).map_err(|e| format!("Could not save {path}: {e}"))
}
