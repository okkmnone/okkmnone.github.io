//! Small animation helpers.

/// Duration of one row's fade-in, in seconds.
const FADE_SECS: f64 = 0.45;
/// Delay between consecutive rows starting to fade in, in seconds.
const STAGGER_SECS: f64 = 0.035;

/// Eased fade-in progress (`0.0..=1.0`) of row `index`, `elapsed` seconds after a page turn.
///
/// Rows start `STAGGER_SECS` apart; the curve is ease-out cubic.
pub fn fade_in(elapsed: f64, index: usize) -> f32 {
    let delay = f64::from(u32::try_from(index).unwrap_or(u32::MAX)) * STAGGER_SECS;
    let t = ((elapsed - delay) / FADE_SECS).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t).powi(3);
    #[allow(clippy::cast_possible_truncation, reason = "value is within 0.0..=1.0")]
    {
        eased as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_zero_and_ends_at_one() {
        assert!(fade_in(0.0, 0).abs() < f32::EPSILON);
        assert!((fade_in(10.0, 0) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn later_rows_start_later() {
        // 0.1s after the turn, row 0 has progressed further than row 5.
        assert!(fade_in(0.1, 0) > fade_in(0.1, 5));
        // row 20 has not started yet (20 * 35ms = 0.7s)
        assert!(fade_in(0.5, 20).abs() < f32::EPSILON);
    }

    #[test]
    fn is_monotonic() {
        let mut last = 0.0;
        for step in 0..=50 {
            let v = fade_in(f64::from(step) * 0.01, 0);
            assert!(v >= last);
            last = v;
        }
    }
}
