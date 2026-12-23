//! What the speed test measured.

use std::time::Duration;

#[derive(Clone, Debug, Default)]
pub struct SpeedResult {
    pub reads: u64,
    pub failed: u64,
    pub seconds: f64,
    pub fastest: Duration,
    pub average: Duration,
    pub slowest: Duration,
}

impl SpeedResult {
    pub fn per_second(&self) -> f64 {
        self.reads as f64 / self.seconds.max(f64::EPSILON)
    }

    pub fn failed_share(&self) -> f64 {
        share(self.failed, self.reads + self.failed)
    }
}

fn share(part: u64, whole: u64) -> f64 {
    if whole == 0 { 0.0 } else { part as f64 / whole as f64 }
}
