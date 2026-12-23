//! An open DMA device and the app state that holds it.

use std::path::Path;
use std::sync::{Arc, Mutex};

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
        Ok(Session {
            vmm,
            device: device.to_owned(),
            ram,
        })
    }

    pub fn ram_bytes(&self) -> u64 {
        ram::total(&self.ram)
    }
}

#[derive(Default)]
pub struct LinkState {
    session: Mutex<Option<Arc<Session>>>,
    connecting: Mutex<bool>,
}

impl LinkState {
    pub fn current(&self) -> Option<Arc<Session>> {
        self.session.lock().expect("link state poisoned").clone()
    }

    pub fn set(&self, session: Option<Arc<Session>>) {
        *self.session.lock().expect("link state poisoned") = session;
    }

    /// Marks a connect in progress; false when one already is.
    pub fn begin_connect(&self) -> bool {
        let mut connecting = self.connecting.lock().expect("link state poisoned");
        !std::mem::replace(&mut *connecting, true)
    }

    pub fn end_connect(&self) {
        *self.connecting.lock().expect("link state poisoned") = false;
    }
}
