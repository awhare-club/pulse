//! The throughput test: 150,000 pages read in large blocks, straight through RAM.

mod blocks;
mod result;
mod test;

pub use result::ThroughputResult;
pub use test::run;
