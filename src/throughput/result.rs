//! What the throughput test measured.

use super::blocks::PAGE;

#[derive(Clone, Debug)]
pub struct ThroughputResult {
    pub pages: u64,
    pub failed: u64,
    pub seconds: f64,
}

impl ThroughputResult {
    /// Megabytes (1,000,000 bytes) of pages that arrived, per second.
    pub fn mb_per_second(&self) -> f64 {
        ((self.pages - self.failed) * PAGE) as f64 / 1_000_000.0 / self.seconds.max(f64::EPSILON)
    }

    pub fn failed_share(&self) -> f64 {
        if self.pages == 0 { 0.0 } else { self.failed as f64 / self.pages as f64 }
    }
}
