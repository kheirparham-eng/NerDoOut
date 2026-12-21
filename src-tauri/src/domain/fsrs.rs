//! FSRS scheduling backed by the official, maintained `fsrs` crate
//! (open-spaced-repetition/fsrs-rs — the same implementation used by Anki).
//!
//! We store each card's `MemoryState` (stability, difficulty and the FSRS-7
//! fast-stability trace) in SQLite and ask the crate for the next state and
//! interval on every review.

use fsrs::{MemoryState, FSRS};
use serde::{Deserialize, Serialize};

/// Desired retention used when the setting is missing or invalid (90%).
const DEFAULT_DESIRED_RETENTION: f32 = 0.9;

/// A card is never scheduled further out than this (100 years).
const MAX_INTERVAL_DAYS: f64 = 36500.0;

/// Minimum interval in days. FSRS reports sub-day intervals for "Again";
/// we schedule those for tomorrow so cards don't loop inside one session.
const MIN_INTERVAL_DAYS: f64 = 1.0;

/// Memory state of a card before a review (`None` = brand-new card).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CardMemoryState {
    pub stability: f64,
    pub difficulty: f64,
    pub stability_fast: f64,
}

/// Result of an FSRS scheduling calculation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SchedulingResult {
    pub next_difficulty: f64,
    pub next_stability: f64,
    pub next_stability_fast: f64,
    pub interval_days: f64,
    pub due_days: f64,
}

/// Compute the next FSRS state and interval for a review.
///
/// * `previous` - card's current memory state, or `None` for a new card
/// * `desired_retention` - target recall probability (0.5..=0.99)
/// * `elapsed_days` - days since the card's last review (0 for new cards)
/// * `rating` - 1 = Again, 2 = Hard, 3 = Good, 4 = Easy
pub fn schedule(
    previous: Option<CardMemoryState>,
    desired_retention: f32,
    elapsed_days: f32,
    rating: i32,
) -> crate::error::Result<SchedulingResult> {
    let fsrs = FSRS::default();

    let retention = if desired_retention.is_finite() && (0.5..=0.99).contains(&desired_retention) {
        desired_retention
    } else {
        DEFAULT_DESIRED_RETENTION
    };
    let elapsed = if elapsed_days.is_finite() && elapsed_days > 0.0 {
        elapsed_days
    } else {
        0.0
    };

    let prev = previous
        .filter(|s| s.stability > 0.0 && s.difficulty > 0.0)
        .map(|s| MemoryState {
            stability: s.stability as f32,
            difficulty: s.difficulty as f32,
            // FSRS-7 keeps a second "fast" trace; rows without one (imports)
            // fall back to the main stability, as FSRS-6 does.
            stability_fast: if s.stability_fast > 0.0 {
                s.stability_fast as f32
            } else {
                s.stability as f32
            },
        });

    let nexts = fsrs
        .next_states_with_elapsed_days(prev, retention, elapsed)
        .map_err(|e| crate::error::AppError::Fsrs(e.to_string()))?;

    let chosen = match rating {
        1 => &nexts.again,
        2 => &nexts.hard,
        3 => &nexts.good,
        _ => &nexts.easy,
    };

    let interval_days = (chosen.interval as f64)
        .round()
        .clamp(MIN_INTERVAL_DAYS, MAX_INTERVAL_DAYS);

    Ok(SchedulingResult {
        next_difficulty: chosen.memory.difficulty as f64,
        next_stability: chosen.memory.stability as f64,
        next_stability_fast: chosen.memory.stability_fast as f64,
        interval_days,
        due_days: interval_days,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_card_good_schedules_days_not_hours() {
        let r = schedule(None, 0.9, 0.0, 3).unwrap();
        assert!(
            r.interval_days >= 1.0,
            "interval should be at least a day, got {}",
            r.interval_days
        );
        assert!(
            r.next_stability > 1.0,
            "a new card rated Good should gain stability, got {}",
            r.next_stability
        );
        assert!((1.0..=10.0).contains(&r.next_difficulty));
        assert!(r.next_stability_fast > 0.0);
    }

    #[test]
    fn again_schedules_tomorrow_not_same_session() {
        let r = schedule(None, 0.9, 0.0, 1).unwrap();
        assert_eq!(r.interval_days, 1.0);
    }

    #[test]
    fn repeated_good_reviews_lengthen_intervals() {
        let first = schedule(None, 0.9, 0.0, 3).unwrap();
        let state = CardMemoryState {
            stability: first.next_stability,
            difficulty: first.next_difficulty,
            stability_fast: first.next_stability_fast,
        };
        let second = schedule(Some(state), 0.9, 5.0, 3).unwrap();
        assert!(
            second.next_stability >= first.next_stability,
            "stability must not shrink on Good: {} -> {}",
            first.next_stability,
            second.next_stability
        );
        assert!(second.interval_days >= first.interval_days);
    }

    #[test]
    fn lapse_shortens_interval() {
        let good = schedule(None, 0.9, 0.0, 3).unwrap();
        let state = CardMemoryState {
            stability: good.next_stability,
            difficulty: good.next_difficulty,
            stability_fast: good.next_stability_fast,
        };
        let again = schedule(Some(state), 0.9, 30.0, 1).unwrap();
        assert!(
            again.interval_days < good.interval_days,
            "Again after 30 days should shorten the interval: {} vs {}",
            again.interval_days,
            good.interval_days
        );
    }

    #[test]
    fn all_ratings_produce_valid_scheduling() {
        for rating in 1..=4 {
            let r = schedule(None, 0.9, 0.0, rating).unwrap();
            assert!((1.0..=10.0).contains(&r.next_difficulty));
            assert!(r.next_stability > 0.0);
            assert!(r.interval_days >= 1.0);
            assert!(r.interval_days <= MAX_INTERVAL_DAYS);
        }
    }

    #[test]
    fn invalid_retention_falls_back_to_default() {
        let nan = schedule(None, f32::NAN, 0.0, 3).unwrap();
        let huge = schedule(None, 5.0, 0.0, 3).unwrap();
        let default = schedule(None, 0.9, 0.0, 3).unwrap();
        assert_eq!(nan.interval_days, default.interval_days);
        assert_eq!(huge.interval_days, default.interval_days);
    }

    #[test]
    fn negative_elapsed_is_treated_as_zero() {
        let r = schedule(None, 0.9, -3.0, 3).unwrap();
        assert!(r.interval_days >= 1.0);
    }
}
