//! The open FPGA card. Read only: pulse never writes to the target.

use memprocfs::{FLAG_NOCACHE, Vmm};

use super::library;
use super::ram::{self, RamRange};

pub struct Card {
    vmm: Vmm<'static>,
    pub ram: Vec<RamRange>,
}

impl Card {
    pub fn open() -> Result<Card, String> {
        let dll = library::vmm()?;
        let args = vec!["-device", "fpga", "-waitinitialize", "-norefresh"];
        let vmm = Vmm::new(&dll.to_string_lossy(), &args)
            .map_err(|e| format!("Could not open the DMA card. Check that it is plugged in and powered on. ({e})"))?;
        let ram = ram::readable(&vmm)?;
        Ok(Card { vmm, ram })
    }

    pub fn ram_bytes(&self) -> u64 {
        ram::total(&self.ram)
    }

    /// Reads physical memory into `buffer`, skipping MemProcFS's cache. Returns how many bytes arrived.
    pub fn read(&self, address: u64, buffer: &mut [u8]) -> usize {
        self.vmm.mem_read_into(address, FLAG_NOCACHE, buffer).unwrap_or(0)
    }
}
