//! The DMA card: MemProcFS beside the exe, the FPGA device, and the target's readable RAM.

mod card;
mod library;
mod ram;
mod vmm;

pub use card::Card;
pub use ram::RamRange;
