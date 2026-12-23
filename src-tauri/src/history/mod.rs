//! Past runs, kept on this PC so a new run can be compared with the last one.

pub mod commands;
mod run;
mod store;

pub use run::{Run, now_ms};
pub use store::add;
