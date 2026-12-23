//! Random read addresses inside readable RAM: aligned, and never crossing the end of a range.

use crate::link::RamRange;

const PAGE: u64 = 4096;

pub struct Addresses {
    /// (first aligned address, how many aligned slots fit) per range
    slots: Vec<(u64, u64)>,
    /// running total of slots, for picking a range in proportion to its size
    ends: Vec<u64>,
    align: u64,
    state: u64,
}

impl Addresses {
    pub fn new(ranges: &[RamRange], size: u32, seed: u64) -> Result<Addresses, String> {
        let size = u64::from(size);
        let align = size.clamp(1, PAGE);
        let slots: Vec<(u64, u64)> = ranges
            .iter()
            .filter_map(|range| {
                let first = range.start.div_ceil(align) * align;
                let last = (range.start + range.len).checked_sub(size)?;
                (last >= first).then(|| (first, (last - first) / align + 1))
            })
            .collect();
        if slots.is_empty() {
            return Err(format!(
                "No RAM range on the target fits a {size} byte read."
            ));
        }
        let ends = slots
            .iter()
            .scan(0, |total, &(_, count)| {
                *total += count;
                Some(*total)
            })
            .collect();
        Ok(Addresses {
            slots,
            ends,
            align,
            state: seed | 1,
        })
    }

    pub fn next(&mut self) -> u64 {
        let total = *self.ends.last().expect("at least one range");
        let pick = self.random() % total;
        let range = self.ends.partition_point(|&end| end <= pick);
        let before = if range == 0 { 0 } else { self.ends[range - 1] };
        let (first, _) = self.slots[range];
        first + (pick - before) * self.align
    }

    /// xorshift64*: fast and good enough to spread reads over RAM.
    fn random(&mut self) -> u64 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        self.state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RANGES: [RamRange; 2] = [
        RamRange {
            start: 0x10_0100,
            len: 0x3000,
        },
        RamRange {
            start: 0x80_0000,
            len: 0x10_0000,
        },
    ];

    #[test]
    fn stays_inside_ranges_and_aligned() {
        let mut addresses = Addresses::new(&RANGES, 0x1000, 7).unwrap();
        for _ in 0..10_000 {
            let pa = addresses.next();
            assert_eq!(pa % 0x1000, 0);
            assert!(
                RANGES
                    .iter()
                    .any(|r| pa >= r.start && pa + 0x1000 <= r.start + r.len),
                "{pa:#x}"
            );
        }
    }

    #[test]
    fn small_reads_align_to_their_size() {
        let mut addresses = Addresses::new(&RANGES, 64, 3).unwrap();
        assert!((0..1000).all(|_| addresses.next().is_multiple_of(64)));
    }

    #[test]
    fn refuses_a_size_no_range_fits() {
        assert!(Addresses::new(&RANGES[..1], 0x10_0000, 1).is_err());
    }
}
