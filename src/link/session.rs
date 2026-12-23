//! An open DMA device.

use std::path::Path;

use memprocfs::Vmm;

use super::library;
use super::ram::{self, RamRange};

pub struct Session {
    pub vmm: Vmm<'static>,
    pub device: String,
    pub ram: Vec<RamRange>,
}

impl Session {
    pub fn open(folder: &Path, device: &str) -> Result<Session, String> {
        if !library::has_vmm(folder) {
            return Err(format!("vmm.dll is not in {}.", folder.display()));
        }
        let dll = library::vmm_path(folder);
        let args = vec!["-device", device, "-waitinitialize", "-norefresh"];
        let vmm = Vmm::new(&dll.to_string_lossy(), &args).map_err(|e| {
            format!(
                "Could not open the DMA device. Check the card's USB cable, the device string, \
                 and that leechcore.dll and FTD3XX.dll sit next to vmm.dll. ({e})"
            )
        })?;
        let ram = ram::readable(&vmm)?;
        Ok(Session { vmm, device: device.to_owned(), ram })
    }

    pub fn ram_bytes(&self) -> u64 {
        ram::total(&self.ram)
    }
}
