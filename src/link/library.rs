//! The folder holding MemProcFS: `vmm.dll`, `leechcore.dll` and `FTD3XX.dll`.

use std::path::{Path, PathBuf};

const VMM: &str = "vmm.dll";

pub fn has_vmm(folder: &Path) -> bool {
    folder.join(VMM).is_file()
}

pub fn vmm_path(folder: &Path) -> PathBuf {
    folder.join(VMM)
}

/// The folder chosen last, then the folder next to `pulse.exe`.
pub fn find(saved: Option<&Path>) -> Option<PathBuf> {
    let beside_exe = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
    [saved.map(Path::to_path_buf), beside_exe].into_iter().flatten().find(|folder| has_vmm(folder))
}

/// Asks the member for the folder; refuses one without `vmm.dll`.
pub fn choose() -> Option<Result<PathBuf, String>> {
    let folder = rfd::FileDialog::new().set_title("Folder that holds vmm.dll").pick_folder()?;
    Some(if has_vmm(&folder) { Ok(folder) } else { Err(format!("vmm.dll is not in {}.", folder.display())) })
}
