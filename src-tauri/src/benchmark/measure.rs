//! Times the reads for one size: a short warm-up, then the measured window.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use memprocfs::FLAG_NOCACHE;

use super::addresses::Addresses;
use super::latency::LatencyLog;
use super::result::SizeResult;
use crate::link::Session;

const WARM_UP: Duration = Duration::from_millis(250);
const TICK: Duration = Duration::from_millis(200);
const MIB: f64 = 1024.0 * 1024.0;

/// A live reading, sent about five times a second.
pub struct Tick {
    pub elapsed: Duration,
    pub mib_per_s: f64,
}

/// Reads `size` bytes at random RAM addresses for `length`. None when stopped, so a cut-short size is dropped.
pub fn measure(
    session: &Session,
    size: u32,
    length: Duration,
    stop: &AtomicBool,
    mut on_tick: impl FnMut(Tick),
) -> Result<Option<SizeResult>, String> {
    let mut addresses = Addresses::new(&session.ram, size, seed())?;
    let mut buffer = vec![0u8; size as usize];
    let read = |addresses: &mut Addresses, buffer: &mut [u8]| {
        let pa = addresses.next();
        matches!(session.vmm.mem_read_into(pa, FLAG_NOCACHE, buffer), Ok(n) if n == buffer.len())
    };

    let warm_until = Instant::now() + WARM_UP;
    while Instant::now() < warm_until {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        read(&mut addresses, &mut buffer);
    }

    let (mut bytes, mut reads, mut failed) = (0u64, 0u64, 0u64);
    let mut latency = LatencyLog::default();
    let start = Instant::now();
    let (mut tick_at, mut tick_bytes) = (start, 0u64);
    while start.elapsed() < length {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let began = Instant::now();
        let ok = read(&mut addresses, &mut buffer);
        if ok {
            latency.push(began.elapsed());
            bytes += u64::from(size);
            reads += 1;
        } else {
            failed += 1;
        }
        if tick_at.elapsed() >= TICK {
            let window = tick_at.elapsed().as_secs_f64();
            on_tick(Tick {
                elapsed: start.elapsed(),
                mib_per_s: (bytes - tick_bytes) as f64 / MIB / window,
            });
            (tick_at, tick_bytes) = (Instant::now(), bytes);
        }
    }
    Ok(Some(SizeResult::new(
        size,
        bytes,
        reads,
        failed,
        start.elapsed(),
        latency.summary(),
    )))
}

fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64)
}
