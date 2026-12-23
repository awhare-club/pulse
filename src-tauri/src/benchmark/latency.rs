//! Per-read latency: every read's time, summarised once a size finishes.

use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Latency {
    pub mean_us: f64,
    pub median_us: f64,
    pub p99_us: f64,
    pub max_us: f64,
}

#[derive(Default)]
pub struct LatencyLog {
    nanos: Vec<u32>,
}

impl LatencyLog {
    pub fn push(&mut self, took: Duration) {
        self.nanos
            .push(u32::try_from(took.as_nanos()).unwrap_or(u32::MAX));
    }

    pub fn summary(mut self) -> Latency {
        if self.nanos.is_empty() {
            return Latency::default();
        }
        self.nanos.sort_unstable();
        let us = |nanos: u32| f64::from(nanos) / 1000.0;
        let at = |share: f64| self.nanos[((self.nanos.len() - 1) as f64 * share).round() as usize];
        let sum: u64 = self.nanos.iter().map(|&n| u64::from(n)).sum();
        Latency {
            mean_us: sum as f64 / self.nanos.len() as f64 / 1000.0,
            median_us: us(at(0.5)),
            p99_us: us(at(0.99)),
            max_us: us(*self.nanos.last().expect("not empty")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarises_microseconds() {
        let mut log = LatencyLog::default();
        for us in 1..=100 {
            log.push(Duration::from_micros(us));
        }
        let latency = log.summary();
        assert_eq!(latency.mean_us, 50.5);
        assert_eq!(latency.median_us, 51.0);
        assert_eq!(latency.p99_us, 99.0);
        assert_eq!(latency.max_us, 100.0);
    }

    #[test]
    fn empty_is_zero() {
        assert_eq!(LatencyLog::default().summary(), Latency::default());
    }
}
