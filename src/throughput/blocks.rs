//! Which blocks to read: page-aligned, 1 MiB at most, inside the RAM ranges, until enough pages are covered.

use crate::device::RamRange;

pub const PAGE: u64 = 4096;
pub const BLOCK_PAGES: u64 = 256;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub address: u64,
    pub pages: u64,
}

/// Starts again at the first range when the target has fewer pages than asked for.
pub fn plan(ranges: &[RamRange], pages: u64) -> Vec<Block> {
    let usable: Vec<(u64, u64)> = ranges
        .iter()
        .filter_map(|range| {
            let first = range.start.div_ceil(PAGE) * PAGE;
            let end = (range.start + range.len) / PAGE * PAGE;
            (end > first).then_some((first, (end - first) / PAGE))
        })
        .collect();
    let mut blocks = Vec::new();
    let mut left = pages;
    while left > 0 && !usable.is_empty() {
        for &(first, count) in &usable {
            let mut offset = 0;
            while offset < count && left > 0 {
                let take = BLOCK_PAGES.min(count - offset).min(left);
                blocks.push(Block { address: first + offset * PAGE, pages: take });
                offset += take;
                left -= take;
            }
            if left == 0 {
                break;
            }
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_exactly_the_pages_asked_for_inside_ram() {
        let ranges = [RamRange { start: 0x10_0800, len: 0x30_0000 }, RamRange { start: 0x100_0000, len: 0x80_0000 }];
        let blocks = plan(&ranges, 1000);
        assert_eq!(blocks.iter().map(|b| b.pages).sum::<u64>(), 1000);
        for block in &blocks {
            assert_eq!(block.address % PAGE, 0);
            assert!(block.pages <= BLOCK_PAGES);
            let end = block.address + block.pages * PAGE;
            assert!(ranges.iter().any(|r| block.address >= r.start && end <= r.start + r.len), "{block:?}");
        }
    }

    #[test]
    fn wraps_around_small_ram() {
        let ranges = [RamRange { start: 0x10_0000, len: 10 * PAGE }];
        let blocks = plan(&ranges, 25);
        assert_eq!(blocks.iter().map(|b| b.pages).sum::<u64>(), 25);
        assert_eq!(blocks[1].address, 0x10_0000);
    }

    #[test]
    fn nothing_to_read_without_ram() {
        assert!(plan(&[], 10).is_empty());
    }
}
