//! Finds the folder holding MemProcFS (`vmm.dll`, `leechcore.dll`, `FTD3XX.dll`) and remembers the member's choice.

use std::fs;
use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

const VMM: &str = "vmm.dll";
const SAVED: &str = "library.txt";

pub fn has_vmm(folder: &Path) -> bool {
    folder.join(VMM).is_file()
}

pub fn vmm_path(folder: &Path) -> PathBuf {
    folder.join(VMM)
}

/// The folder chosen last, then the folder next to `pulse.exe`.
pub fn find(app: &AppHandle) -> Option<PathBuf> {
    let saved = saved_file(app)
        .and_then(|file| fs::read_to_string(file).ok())
        .map(|text| PathBuf::from(text.trim()));
    let beside_exe = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    [saved, beside_exe]
        .into_iter()
        .flatten()
        .find(|folder| has_vmm(folder))
}

pub fn remember(app: &AppHandle, folder: &Path) -> Result<(), String> {
    let file = saved_file(app).ok_or("Pulse has no app data folder.")?;
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(file, folder.to_string_lossy().as_bytes()).map_err(|e| e.to_string())
}

fn saved_file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|dir| dir.join(SAVED))
}
