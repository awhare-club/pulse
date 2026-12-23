//! Swapping the running exe. Windows lets a running exe be renamed but not overwritten, so the old
//! one moves aside to `pulse.exe.old`, the new one takes its name, and the next start deletes the
//! old one.

use std::path::PathBuf;
use std::process::Command;

pub fn replace(new_exe: &[u8]) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|_| "could not find pulse.exe")?;
    let staged = with_suffix(&exe, ".new");
    let old = with_suffix(&exe, ".old");
    std::fs::write(&staged, new_exe).map_err(|_| "could not write next to pulse.exe")?;
    let _ = std::fs::remove_file(&old);
    if std::fs::rename(&exe, &old).is_err() {
        let _ = std::fs::remove_file(&staged);
        return Err("could not move the running pulse.exe aside".into());
    }
    if std::fs::rename(&staged, &exe).is_err() {
        let _ = std::fs::rename(&old, &exe);
        let _ = std::fs::remove_file(&staged);
        return Err("could not put the new pulse.exe in place".into());
    }
    Ok(())
}

/// Runs the new exe in this console with the same arguments and returns its exit code.
pub fn restart() -> i32 {
    let Ok(exe) = std::env::current_exe() else { return 1 };
    Command::new(exe).args(std::env::args_os().skip(1)).status().ok().and_then(|status| status.code()).unwrap_or(1)
}

/// The previous exe, left behind by the last update.
pub fn clean_up() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(with_suffix(&exe, ".old"));
    }
}

fn with_suffix(exe: &std::path::Path, suffix: &str) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}
