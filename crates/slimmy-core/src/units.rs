//! Byte-size parsing and locale-neutral formatting. Localized formatting lives in `slimmy-i18n`.

use crate::{Error, Result};

const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];

/// Split a byte count into a scaled value and a binary unit index (0 = bytes, 1 = KiB, ...).
pub fn scale(bytes: u64) -> (f64, usize) {
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    (value, unit)
}

pub fn unit_name(index: usize) -> &'static str {
    UNITS[index.min(UNITS.len() - 1)]
}

/// English, stable formatting (`12.3 MiB`), used in logs and as the i18n fallback.
pub fn format_bytes(bytes: u64) -> String {
    let (value, unit) = scale(bytes);
    if unit == 0 { format!("{bytes} B") } else { format!("{value:.1} {}", UNITS[unit]) }
}

/// Parse sizes such as `512`, `64K`, `128KiB`, `1.5G`, `20 GB`. Decimal suffixes are treated as
/// binary multiples, which is what people mean when they size caches and budgets.
pub fn parse_bytes(input: &str) -> Result<u64> {
    let s = input.trim();
    let split = s.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(s.len());
    let (num, suffix) = s.split_at(split);
    let value: f64 = num.parse().map_err(|_| Error::Invalid(format!("invalid size: {input}")))?;
    let suffix = suffix.trim().to_ascii_lowercase();
    let power = match suffix.trim_end_matches("ib").trim_end_matches('b') {
        "" => 0,
        "k" => 1,
        "m" => 2,
        "g" => 3,
        "t" => 4,
        "p" => 5,
        _ => return Err(Error::Invalid(format!("invalid size unit: {input}"))),
    };
    let bytes = value * 1024f64.powi(power);
    if !bytes.is_finite() || bytes < 0.0 || bytes > u64::MAX as f64 {
        return Err(Error::Invalid(format!("size out of range: {input}")));
    }
    Ok(bytes.round() as u64)
}

/// Share of `part` in `whole` as a percentage, 0 when `whole` is 0.
pub fn percent(part: u64, whole: u64) -> f64 {
    if whole == 0 { 0.0 } else { part as f64 * 100.0 / whole as f64 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1.0 KiB");
        assert_eq!(format_bytes(1024 * 1024 * 3 / 2), "1.5 MiB");
    }

    #[test]
    fn parses() {
        assert_eq!(parse_bytes("512").unwrap(), 512);
        assert_eq!(parse_bytes("64K").unwrap(), 65536);
        assert_eq!(parse_bytes("128KiB").unwrap(), 131072);
        assert_eq!(parse_bytes("1.5 g").unwrap(), 1610612736);
        assert_eq!(parse_bytes("20 GB").unwrap(), 20 * 1024 * 1024 * 1024);
        assert!(parse_bytes("ten").is_err());
        assert!(parse_bytes("5 parsecs").is_err());
    }
}
