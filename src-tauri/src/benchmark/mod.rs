//! The read test: a plan of sizes, random addresses in RAM, timed reads, and live progress.

mod addresses;
pub mod commands;
mod events;
mod latency;
mod measure;
mod plan;
mod result;
mod runner;

pub use result::SizeResult;
pub use runner::BenchState;
