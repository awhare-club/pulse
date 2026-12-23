//! Where pulse keeps its files on this PC: %APPDATA%\awhare\pulse.

use std::path::PathBuf;

pub fn data_dir() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|appdata| PathBuf::from(appdata).join("awhare").join("pulse"))
}
