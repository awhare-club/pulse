//! What a test reads: which sizes, and for how long each.

const MAX_SIZES: usize = 12;
const MIN_SIZE: u32 = 8;
const MAX_SIZE: u32 = 16 * 1024 * 1024;
const MIN_SECONDS: u32 = 1;
const MAX_SECONDS: u32 = 60;

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub sizes: Vec<u32>,
    pub seconds_per_size: u32,
}

impl Plan {
    pub fn total_seconds(&self) -> f32 {
        // each size has a 250 ms warm-up before its timed window
        self.sizes.len() as f32 * (self.seconds_per_size as f32 + 0.25)
    }

    pub fn check(&self) -> Result<(), String> {
        if self.sizes.is_empty() || self.sizes.len() > MAX_SIZES {
            return Err(format!("Pick 1 to {MAX_SIZES} sizes."));
        }
        if let Some(size) = self.sizes.iter().find(|&&s| !(MIN_SIZE..=MAX_SIZE).contains(&s)) {
            return Err(format!("{size} bytes is outside 8 B to 16 MiB."));
        }
        if !(MIN_SECONDS..=MAX_SECONDS).contains(&self.seconds_per_size) {
            return Err(format!("Time per size must be {MIN_SECONDS} to {MAX_SECONDS} seconds."));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(sizes: &[u32], seconds: u32) -> Plan {
        Plan { sizes: sizes.to_vec(), seconds_per_size: seconds }
    }

    #[test]
    fn accepts_a_normal_plan() {
        assert!(plan(&[4096, 65536], 6).check().is_ok());
    }

    #[test]
    fn refuses_bad_sizes_and_times() {
        assert!(plan(&[], 6).check().is_err());
        assert!(plan(&[4], 6).check().is_err());
        assert!(plan(&[MAX_SIZE + 1], 6).check().is_err());
        assert!(plan(&[4096], 0).check().is_err());
        assert!(plan(&[4096], 61).check().is_err());
    }
}
