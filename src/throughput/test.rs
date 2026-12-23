//! Reads every planned block once and times the whole pass.

use std::time::{Duration, Instant};

use super::blocks::{self, BLOCK_PAGES, PAGE};
use super::result::ThroughputResult;
use crate::device::Card;

pub const PAGES: u64 = 150_000;

/// `progress` gets the share done and the pages read so far, a few times a second.
pub fn run(card: &Card, mut progress: impl FnMut(f64, u64)) -> Result<ThroughputResult, String> {
    let plan = blocks::plan(&card.ram, PAGES);
    if plan.is_empty() {
        return Err("The target has no RAM to read.".into());
    }
    let mut buffer = vec![0u8; (BLOCK_PAGES * PAGE) as usize];
    let (mut done, mut failed) = (0u64, 0u64);
    let start = Instant::now();
    let mut shown = start;
    for block in &plan {
        let wanted = (block.pages * PAGE) as usize;
        let arrived = card.read(block.address, &mut buffer[..wanted]) as u64;
        failed += block.pages - arrived / PAGE;
        done += block.pages;
        if shown.elapsed() >= Duration::from_millis(100) {
            progress(done as f64 / PAGES as f64, done);
            shown = Instant::now();
        }
    }
    if failed == done {
        return Err("Every page failed to read. The card could not read the target's memory.".into());
    }
    Ok(ThroughputResult { pages: done, failed, seconds: start.elapsed().as_secs_f64() })
}
