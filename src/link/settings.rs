//! What the link remembers between runs: the MemProcFS folder and the device string.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::app::data_dir;

const FILE: &str = "link.json";

#[derive(Serialize, Deserialize)]
pub struct LinkSettings {
    pub library: Option<PathBuf>,
    pub device: String,
}

impl Default for LinkSettings {
    fn default() -> Self {
        LinkSettings { library: None, device: "fpga".into() }
    }
}

impl LinkSettings {
    pub fn load() -> LinkSettings {
        data_dir()
            .and_then(|dir| std::fs::read_to_string(dir.join(FILE)).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(dir) = data_dir() else { return };
        if std::fs::create_dir_all(&dir).is_ok()
            && let Ok(text) = serde_json::to_string_pretty(self)
        {
            let _ = std::fs::write(dir.join(FILE), text);
        }
    }
}
