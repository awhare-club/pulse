//! Times the reads: a short warm-up that is not counted, then the measured window.

use std::time::{Duration, Instant};

use super::addresses::Addresses;
use super::result::SpeedResult;
use crate::device::Card;

const PAGE: u32 = 4096;
const WARM_UP: Duration = Duration::from_millis(300);
const LENGTH: Duration = Duration::from_secs(5);

/// `progress` gets the share done, from 0 to 1, a few times a second.
pub fn run(card: &Card, mut progress: impl FnMut(f64)) -> Result<SpeedResult, String> {
    let mut addresses = Addresses::new(&card.ram, PAGE, seed())?;
    let mut buffer = vec![0u8; PAGE as usize];

    let warm_until = Instant::now() + WARM_UP;
    while Instant::now() < warm_until {
        card.read(addresses.next(), &mut buffer);
    }

    let (mut reads, mut failed, mut total) = (0u64, 0u64, Duration::ZERO);
    let (mut fastest, mut slowest) = (Duration::MAX, Duration::ZERO);
    let start = Instant::now();
    let mut shown = start;
    while start.elapsed() < LENGTH {
        let began = Instant::now();
        let arrived = card.read(addresses.next(), &mut buffer);
        let took = began.elapsed();
        if arrived == buffer.len() {
            reads += 1;
            total += took;
            fastest = fastest.min(took);
            slowest = slowest.max(took);
        } else {
            failed += 1;
        }
        if shown.elapsed() >= Duration::from_millis(100) {
            progress(start.elapsed().as_secs_f64() / LENGTH.as_secs_f64());
            shown = Instant::now();
        }
    }

    if reads == 0 {
        return Err("Every read failed. The card is connected but could not read the target's memory.".into());
    }
    Ok(SpeedResult {
        reads,
        failed,
        seconds: start.elapsed().as_secs_f64(),
        fastest,
        average: total / u32::try_from(reads).unwrap_or(u32::MAX),
        slowest,
    })
}

fn seed() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)
}
