//! `cargo preview`: writes a finished run with made-up numbers to target/preview.ansi, without a DMA card.

use std::time::Duration;

use super::{header, report, step};
use crate::speed::SpeedResult;
use crate::throughput::ThroughputResult;
use crate::verdict::Report;

#[test]
#[ignore = "writes target/preview.ansi; run with cargo preview"]
fn preview() {
    let mut out = Vec::new();
    header(&mut out, "0.2.0").unwrap();
    step::done(&mut out, "DMA card", "31.9 GiB of RAM").unwrap();
    out.extend(b"\n");
    step::done(&mut out, "Speed test", "5.0 s").unwrap();
    out.extend(b"\n");
    step::progress(&mut out, "Throughput test", 0.62, "93,000 pages").unwrap();
    out.extend(b"\n");
    let speed = SpeedResult {
        reads: 28_355,
        failed: 0,
        seconds: 5.0,
        fastest: Duration::from_micros(158),
        average: Duration::from_micros(176),
        slowest: Duration::from_micros(533),
    };
    let throughput = ThroughputResult { pages: 150_000, failed: 0, seconds: 3.3 };
    report::write(&mut out, &Report::new(speed, throughput, Duration::from_secs(9))).unwrap();
    let slow = Report::new(
        SpeedResult { reads: 9_000, failed: 400, seconds: 5.0, ..Default::default() },
        ThroughputResult { pages: 150_000, failed: 0, seconds: 6.0 },
        Duration::from_secs(12),
    );
    report::write(&mut out, &slow).unwrap();
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/target/preview.ansi"), out).unwrap();
}
