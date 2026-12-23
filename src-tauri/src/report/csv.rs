//! A run as CSV: a header row, then one row per size.

use crate::history::Run;

const HEADER: &str = "size_bytes,mib_per_s,reads_per_s,reads,failed,seconds,latency_mean_us,latency_median_us,latency_p99_us,latency_max_us";

pub fn write(run: &Run) -> String {
    let rows = run.results.iter().map(|r| {
        format!(
            "{},{:.2},{:.1},{},{},{:.3},{:.2},{:.2},{:.2},{:.2}",
            r.size,
            r.mib_per_s,
            r.reads_per_s,
            r.reads,
            r.failed,
            r.seconds,
            r.latency.mean_us,
            r.latency.median_us,
            r.latency.p99_us,
            r.latency.max_us
        )
    });
    std::iter::once(HEADER.to_owned())
        .chain(rows)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}
