//! MemProcFS (`vmm.dll`, `leechcore.dll`, `FTD3XX.dll`) sits next to `pulse.exe`.

use std::path::PathBuf;

pub fn vmm() -> Result<PathBuf, String> {
    let folder = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(PathBuf::from))
        .ok_or("Could not find the folder pulse.exe runs from.")?;
    let dll = folder.join("vmm.dll");
    if dll.is_file() {
        Ok(dll)
    } else {
        Err(format!("vmm.dll is missing. Put vmm.dll, leechcore.dll and FTD3XX.dll in {}.", folder.display()))
    }
}
