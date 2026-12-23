//! One finished test, as kept in history and exported.

use serde::{Deserialize, Serialize};

use crate::benchmark::SizeResult;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub id: String,
    /// Unix time in milliseconds
    pub started_at: u64,
    pub device: String,
    pub ram_bytes: u64,
    pub seconds_per_size: u32,
    /// Stopped by the member: the sizes it holds finished, later ones never ran
    pub stopped: bool,
    pub results: Vec<SizeResult>,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

#[cfg(test)]
impl Run {
    /// A believable run for screen previews: `speed` scales every size's throughput.
    pub fn sample(started_at: u64, speed: f64) -> Run {
        use crate::benchmark::{Latency, SizeResult};
        let results = [(4096, 26.4), (16384, 98.0), (65536, 362.0), (262144, 401.0), (1048576, 384.0)]
            .into_iter()
            .map(|(size, mib)| {
                let mib_per_s = mib * speed;
                let reads_per_s = mib_per_s * 1048576.0 / f64::from(size);
                let mean_us = 1e6 / reads_per_s;
                SizeResult {
                    size,
                    bytes: (mib_per_s * 6.0 * 1048576.0) as u64,
                    reads: (reads_per_s * 6.0) as u64,
                    failed: 0,
                    seconds: 6.0,
                    mib_per_s,
                    reads_per_s,
                    latency: Latency {
                        mean_us,
                        median_us: mean_us * 0.95,
                        p99_us: mean_us * 2.4,
                        max_us: mean_us * 6.0,
                    },
                }
            })
            .collect();
        Run {
            id: started_at.to_string(),
            started_at,
            device: "fpga".into(),
            ram_bytes: 33_600_000_000,
            seconds_per_size: 6,
            stopped: false,
            results,
        }
    }
}
