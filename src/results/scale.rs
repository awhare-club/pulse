//! The chart's vertical scale.

/// The next round number at or above the largest value (1, 2, 2.5, 5 × 10ⁿ).
pub fn nice_max(value: f64) -> f64 {
    if value <= 0.0 {
        return 100.0;
    }
    let step = 10f64.powf(value.log10().floor());
    let factor = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().find(|f| f * step >= value).unwrap_or(10.0);
    factor * step
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_up_to_a_nice_number() {
        assert_eq!(nice_max(0.0), 100.0);
        assert_eq!(nice_max(388.6), 500.0);
        assert_eq!(nice_max(26.9), 50.0);
        assert_eq!(nice_max(180.0), 200.0);
        assert_eq!(nice_max(2000.0), 2000.0);
    }
}
