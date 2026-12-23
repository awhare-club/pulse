//! How numbers read: thousands separated, units spelled the same everywhere.

use std::time::Duration;

pub fn count(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

pub fn percent(share: f64) -> String {
    format!("{:.2}%", share * 100.0)
}

pub fn micros(duration: Duration) -> String {
    format!("{} µs", count(duration.as_micros() as u64))
}

pub fn seconds(seconds: f64) -> String {
    format!("{seconds:.1} s")
}

pub fn pages(pages: u64) -> String {
    format!("{} pages", count(pages))
}

pub fn ram(bytes: u64) -> String {
    format!("{:.1} GiB of RAM", bytes as f64 / (1u64 << 30) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(count(0), "0");
        assert_eq!(count(150_000), "150,000");
        assert_eq!(count(28_276), "28,276");
        assert_eq!(percent(0.0), "0.00%");
        assert_eq!(micros(Duration::from_micros(1_533)), "1,533 µs");
        assert_eq!(ram(34_359_738_368), "32.0 GiB of RAM");
    }
}
