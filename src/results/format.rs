//! Numbers as pulse shows them: binary units, one decimal, thousands grouped.

const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];

/// 4096 → "4 KiB", 33_600_000_000 → "31.3 GiB"
pub fn bytes(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 || value.fract() == 0.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// 1234.56 → "1,234.6"
pub fn rate(value: f64) -> String {
    let text = format!("{value:.1}");
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, "0"));
    format!("{}.{fraction}", group(whole))
}

pub fn micros(value: f64) -> String {
    rate(value)
}

/// 6726.4 → "6,726"
pub fn count(value: f64) -> String {
    group(&format!("{:.0}", value.max(0.0)))
}

/// +4.2% / −3.0%; a dash when there is nothing to compare with
pub fn change(change: Option<f64>) -> String {
    match change.filter(|c| c.is_finite()) {
        None => "–".into(),
        Some(c) => {
            let sign = if c > 0.0 {
                "+"
            } else if c < 0.0 {
                "−"
            } else {
                ""
            };
            format!("{sign}{:.1}%", (c * 100.0).abs())
        }
    }
}

/// Unix milliseconds → "23 Dec 2026, 00:59" in local time
pub fn date(ms: u64) -> String {
    use chrono::{Local, TimeZone};
    Local
        .timestamp_millis_opt(ms as i64)
        .single()
        .map_or_else(String::new, |t| t.format("%-d %b %Y, %H:%M").to_string())
}

fn group(digits: &str) -> String {
    let (sign, digits) = digits.strip_prefix('-').map_or(("", digits), |d| ("-", d));
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    format!("{sign}{out}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_units_rates_and_changes() {
        assert_eq!(bytes(64), "64 B");
        assert_eq!(bytes(4096), "4 KiB");
        assert_eq!(bytes(33_600_000_000), "31.3 GiB");
        assert_eq!(rate(1234.56), "1,234.6");
        assert_eq!(rate(23.0), "23.0");
        assert_eq!(count(6726.4), "6,726");
        assert_eq!(count(1_000_000.0), "1,000,000");
        assert_eq!(change(Some(0.042)), "+4.2%");
        assert_eq!(change(Some(-0.03)), "−3.0%");
        assert_eq!(change(None), "–");
    }
}
