//! What one read size measured.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::latency::Latency;

const MIB: f64 = 1024.0 * 1024.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SizeResult {
    pub size: u32,
    pub bytes: u64,
    pub reads: u64,
    pub failed: u64,
    pub seconds: f64,
    pub mib_per_s: f64,
    pub reads_per_s: f64,
    pub latency: Latency,
}

impl SizeResult {
    pub fn new(
        size: u32,
        bytes: u64,
        reads: u64,
        failed: u64,
        took: Duration,
        latency: Latency,
    ) -> SizeResult {
        let seconds = took.as_secs_f64().max(f64::EPSILON);
        SizeResult {
            size,
            bytes,
            reads,
            failed,
            seconds,
            mib_per_s: bytes as f64 / MIB / seconds,
            reads_per_s: reads as f64 / seconds,
            latency,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_come_from_measured_time() {
        let result = SizeResult::new(
            4096,
            8 * 1024 * 1024,
            2048,
            3,
            Duration::from_secs(2),
            Latency::default(),
        );
        assert_eq!(result.mib_per_s, 4.0);
        assert_eq!(result.reads_per_s, 1024.0);
    }
}
