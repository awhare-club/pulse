//! The speed test: single 4 KiB reads at random RAM addresses, one after another, for a few seconds.

mod addresses;
mod result;
mod test;

pub use result::SpeedResult;
pub use test::run;
