//! History commands for the interface.

use tauri::AppHandle;

use super::{Run, store};

#[tauri::command]
pub fn history_list(app: AppHandle) -> Vec<Run> {
    store::list(&app)
}

#[tauri::command]
pub fn history_clear(app: AppHandle) -> Result<(), String> {
    store::clear(&app)
}
