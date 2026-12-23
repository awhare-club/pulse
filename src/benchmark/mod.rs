//! The read test: a plan of sizes, random addresses in RAM, timed reads on a worker thread, and its screens.

mod addresses;
mod events;
mod latency;
mod measure;
mod meter_view;
mod model;
mod plan;
mod plan_view;
mod presets;
mod result;
mod runner;
#[cfg(test)]
mod screens;
pub mod test_view;

#[cfg(test)]
pub use latency::Latency;
pub use model::Bench;
pub use result::SizeResult;
