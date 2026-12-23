//! Past runs, kept on this PC so a new run can be compared with the last one, and their tab.

pub mod history_view;
mod model;
mod run;
mod store;

pub use model::History;
pub use run::{Run, now_ms};
pub use store::add;
