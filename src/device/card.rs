//! The open FPGA card. Read only: pulse never writes to the target.

use super::library;
use super::ram::{self, RamRange};
use super::vmm::Vmm;

pub struct Card {
    vmm: Vmm,
    pub ram: Vec<RamRange>,
}

impl Card {
    pub fn open() -> Result<Card, String> {
        let dll = library::vmm()?;
        let vmm = Vmm::open(&dll, &["-device", "fpga", "-waitinitialize", "-norefresh"])
            .map_err(|e| format!("Could not open the DMA card. Check that it is plugged in and powered on. ({e})"))?;
        let ram = ram::readable(vmm.memory_map()?)?;
        Ok(Card { vmm, ram })
    }

    pub fn ram_bytes(&self) -> u64 {
        ram::total(&self.ram)
    }

    /// Reads physical memory into `buffer`. Returns how many bytes arrived.
    pub fn read(&self, address: u64, buffer: &mut [u8]) -> usize {
        self.vmm.read(address, buffer)
    }
}
