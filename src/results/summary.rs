//! The plain-text summary Copy puts on the clipboard.

use super::format;
use crate::history::Run;

pub fn summary(run: &Run) -> String {
    let stopped = if run.stopped { ", stopped early" } else { "" };
    let mut lines = vec![
        format!("awhare pulse, {}", format::date(run.started_at)),
        format!("Device {}, {} s per size{stopped}", run.device, run.seconds_per_size),
        String::new(),
    ];
    lines.extend(run.results.iter().map(|r| {
        format!(
            "{:<8} {:>9} MiB/s  {:>8} reads/s  {:>8} µs",
            format::bytes(u64::from(r.size)),
            format::rate(r.mib_per_s),
            format::count(r.reads_per_s),
            format::micros(r.latency.mean_us)
        )
    }));
    lines.join("\n")
}
