//! The DMA device: where MemProcFS lives, opening and closing it, the RAM it may read, and its screens.

pub mod badge_view;
mod library;
mod model;
mod ram;
mod session;
mod settings;
pub mod setup_view;

pub use model::Link;
pub use ram::RamRange;
pub use session::Session;
