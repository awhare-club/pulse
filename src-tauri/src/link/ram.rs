//! The target's readable physical RAM, from MemProcFS's memory map.

use memprocfs::Vmm;
use serde::Serialize;

/// The first MiB holds legacy BIOS and device areas; pulse never reads there.
const LOW_MEMORY: u64 = 0x10_0000;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct RamRange {
    pub start: u64,
    pub len: u64,
}

pub fn readable(vmm: &Vmm<'_>) -> Result<Vec<RamRange>, String> {
    let map = vmm
        .map_memory()
        .map_err(|e| format!("Could not read the target's memory map: {e}"))?;
    let ranges = above_low_memory(map.iter().map(|entry| (entry.pa, entry.cb)));
    if ranges.is_empty() {
        return Err("The target reported no readable RAM.".into());
    }
    Ok(ranges)
}

pub fn total(ranges: &[RamRange]) -> u64 {
    ranges.iter().map(|range| range.len).sum()
}

fn above_low_memory(entries: impl Iterator<Item = (u64, u64)>) -> Vec<RamRange> {
    entries
        .filter_map(|(pa, cb)| {
            let start = pa.max(LOW_MEMORY);
            let end = pa.saturating_add(cb);
            (end > start).then(|| RamRange {
                start,
                len: end - start,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_and_trims_the_first_mib() {
        let ranges = above_low_memory(
            [
                (0x1000, 0x9_F000),
                (0x8_0000, 0x10_0000),
                (0x40_0000, 0x1000),
            ]
            .into_iter(),
        );
        assert_eq!(
            ranges,
            vec![
                RamRange {
                    start: 0x10_0000,
                    len: 0x8_0000
                },
                RamRange {
                    start: 0x40_0000,
                    len: 0x1000
                }
            ]
        );
    }
}
