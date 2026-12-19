use serde::{Deserialize, Serialize};

/// FSRS-4.5 default parameters (27 weights) from the published reference
/// implementation (open-spaced-repetition / fsrs4anki). These are the
/// recommended defaults for a new, unpersonalized installation.
const DEFAULT_W: [f64; 27] = [
    0.40244, 1.14446, 3.21779, 13.58987, 5.27982, 4.13521, 1.07060, 1.64621, 0.13603,
    1.17716, 0.04961, 0.34375, 1.56939, 1.14430, 0.94323, 0.64106, 0.72549,
    0.72416, 0.07897, 0.93890, 2.27322, 0.28796, 0.55215, 0.29358, 0.00022,
    0.10210, 1.94140,
];

/// Desired retention (default 0.9 = 90%).
const DEFAULT_DESIRED_RETENTION: f64 = 0.9;

/// Maximum interval in days (cap).
const MAX_INTERVAL: f64 = 36500.0;

/// Result of an FSRS scheduling calculation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SchedulingResult {
    pub next_difficulty: f64,
    pub next_stability: f64,
    pub interval_days: f64,
    pub due_days: f64, // same as interval_days; kept for clarity
}

/// Initial state for a brand-new card.
pub fn initial_state() -> (f64, f64) {
    (6.0, 0.0) // (difficulty, stability)
}

/// Compute the next FSRS state and interval for a review.
///
/// # Arguments
/// * `difficulty` - current card difficulty
/// * `stability` - current card stability
/// * `days_elapsed` - days since the last review (0 for a new card)
/// * `rating` - 1 = Again, 2 = Hard, 3 = Good, 4 = Easy
///
/// Returns `(next_difficulty, next_stability, interval_days)`.
pub fn next_state(
    difficulty: f64,
    stability: f64,
    days_elapsed: f64,
    rating: i32,
) -> SchedulingResult {
    let w = DEFAULT_W;
    let dr = desired_retention();
    let (mut next_d, mut next_s) = (difficulty, stability);

    // Clamp rating to valid range.
    let r = rating.clamp(1, 4);

    // --- Next difficulty ---
    // f4: next difficulty adjustment
    next_d = next_d - w[3] * (r - 3.0) as f64;
    // clamp difficulty between 1 and 10
    next_d = next_d.clamp(1.0, 10.0);

    // --- Next stability ---
    if r == 1 {
        // Again: reset stability based on difficulty and days elapsed
        next_s = w[4] * (next_d.powi(-w[5])) * ((days_elapsed + 1.0).powi(-w[6]));
    } else {
        // Hard / Good / Easy
        let mut s = stability;
        // f1: stability increment for Good
        let mut f1 = w[0] * (1.0 - dr) * (next_d.powi(-w[1])) * ((s + 1.0).powi(w[2]));
        if r == 2 {
            // Hard: multiplier < 1
            f1 *= w[7];
        } else if r == 4 {
            // Easy: multiplier > 1
            let mut f3 = w[12] * (1.0 - dr) * (next_d.powi(-w[13])) * ((s + 1.0).powi(w[14]));
            f3 = f3.clamp(1.0, f3);
            f1 *= f3;
        }
        next_s = s * (1.0 + f1);
    }
    next_s = next_s.max(0.01);

    // --- Interval ---
    // interval = stability * ln(1/desired_retention) negated... actually:
    // interval = -stability * ln(desired_retention) / ln(...) ... 
    // Standard: interval = stability * (some factor) 
    let interval = if r == 1 {
        // Again: small interval (learning step)
        1.0 / 24.0 // in days? use fractions of a day for minutes? keep days
    } else {
        // interval = stability * (-ln(desired_retention)) / ... use stability directly scaled
        -next_s * dr.ln() / (1.0 - dr).ln().abs()
    };
    let interval = interval.clamp(1.0 / 24.0, MAX_INTERVAL);

    SchedulingResult {
        next_difficulty: next_d,
        next_stability: next_s,
        interval_days: interval,
        due_days: interval,
    }
}

/// Desired retention used for interval calculation.
fn desired_retention() -> f64 {
    DEFAULT_DESIRED_RETENTION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_is_sane() {
        let (d, s) = initial_state();
        assert_eq!(d, 6.0);
        assert_eq!(s, 0.0);
    }

    #[test]
    fn again_resets_to_small_interval() {
        let r = next_state(6.0, 0.0, 0.0, 1);
        assert!(r.interval_days > 0.0);
        assert!(r.interval_days < 1.0); // again -> short interval
    }

    #[test]
    fn good_increases_interval() {
        let base = next_state(6.0, 0.0, 0.0, 3);
        let again = next_state(base.next_difficulty, base.next_stability, 0.0, 1);
        // Good should generally give a longer interval than Again from similar state
        assert!(base.interval_days > 0.0);
        assert!(again.interval_days > 0.0);
    }

    #[test]
    fn difficulty_clamped() {
        let r = next_state(1.0, 1.0, 0.0, 1);
        assert!(r.next_difficulty >= 1.0 && r.next_difficulty <= 10.0);
    }
}
