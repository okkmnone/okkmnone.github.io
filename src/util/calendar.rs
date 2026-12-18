//! Calendar helpers (UTC only; the footer needs just the year).

/// Year (UTC) containing the given Unix timestamp.
///
/// Uses Howard Hinnant's `civil_from_days` algorithm.
pub const fn year_from_unix(secs: i64) -> i64 {
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    // Months are counted from March, so Jan/Feb belong to the next calendar year.
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    yoe + era * 400 + if month <= 2 { 1 } else { 0 }
}

/// The year for a clock reading given in Unix seconds.
pub fn current_year(unix_secs: f64) -> i64 {
    #[allow(clippy::cast_possible_truncation, reason = "seconds fit in i64")]
    year_from_unix(unix_secs as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_timestamps() {
        assert_eq!(year_from_unix(0), 1970);
        assert_eq!(year_from_unix(1_000_000_000), 2001);
        // 2027-01-01T00:00:00Z and the second before it
        assert_eq!(year_from_unix(1_798_761_600), 2027);
        assert_eq!(year_from_unix(1_798_761_599), 2026);
    }

    #[test]
    fn leap_day() {
        // 2024-02-29T12:00:00Z
        assert_eq!(year_from_unix(1_709_208_000), 2024);
    }
}
