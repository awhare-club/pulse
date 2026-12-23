//! The DMA device: where MemProcFS lives, opening and closing it, and the RAM it may read.

pub mod commands;
mod library;
mod ram;
mod session;

pub use ram::RamRange;
pub use session::{LinkState, Session};
