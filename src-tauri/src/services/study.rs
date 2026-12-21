use crate::db::{CardDao, ReviewDao};
use crate::domain::fsrs::{initial_state, next_state, SchedulingResult};
use crate::error::Result;
use crate::{now_utc, CardState, Rating};
use rusqlite::Connection;

/// Record a review for a card, applying FSRS scheduling and persisting the
/// review history in a single transaction.
pub fn record_review(
    conn: &Connection,
    card_id: i64,
    rating: i32,
    duration_ms: i64,
) -> Result<SchedulingResult> {
    let rating_enum = Rating::from(rating);
    let tx = conn.unchecked_transaction()?;

    // Load current card state.
    let card = CardDao::get(&tx, card_id)?
        .ok_or_else(|| crate::error::AppError::NotFound(format!("card {card_id}")))?;

    let (difficulty, stability) = if card.reps == 0 {
        initial_state()
    } else {
        (card.difficulty, card.stability)
    };

    // Days elapsed since last review (use updated_at as proxy, fallback to created_at).
    let days_elapsed = days_between(&card.updated_at, &now_utc());

    let scheduling = next_state(difficulty, stability, days_elapsed, rating);
    let new_due = add_days(&now_utc(), scheduling.interval_days);

    // Determine next card state.
    let (new_state, new_step) = match rating_enum {
        Rating::Again => (1, 0), // learning
        Rating::Hard => {
            if card.state == CardState::New { (1, 0) } else { (2, card.step) }
        }
        Rating::Good => {
            if card.state == CardState::New { (1, 0) } else { (2, 0) }
        }
        Rating::Easy => (2, 0), // review
    };

    // Update card.
    let now = now_utc();
    tx.execute(
        "UPDATE cards SET
            due = ?1, interval = ?2, stability = ?3, difficulty = ?4,
            reps = reps + 1, state = ?5, step = ?6,
            lapses = lapses + CASE WHEN ?7 = 1 THEN 1 ELSE 0 END,
            updated_at = ?8
         WHERE id = ?9 AND deleted = 0",
        rusqlite::params![
            new_due,
            scheduling.interval_days,
            scheduling.next_stability,
            scheduling.next_difficulty,
            new_state,
            new_step,
            rating,
            now,
            card_id,
        ],
    )?;

    // Insert review history.
    let review = crate::db::models::NewReview {
        card_id,
        rating: rating_enum,
        reviewed_at: now_utc(),
        interval_before: card.interval,
        interval_after: scheduling.interval_days,
        stability_before: stability,
        stability_after: scheduling.next_stability,
        difficulty_before: difficulty,
        difficulty_after: scheduling.next_difficulty,
        due_before: card.due.clone(),
        due_after: new_due.clone(),
        review_duration_ms: duration_ms,
    };
    ReviewDao::insert(&tx, &review)?;

    tx.commit()?;
    Ok(scheduling)
}

/// Days between two RFC3339 timestamps (fractional).
fn days_between(a: &str, b: &str) -> f64 {
    let da = chrono::DateTime::parse_from_rfc3339(a).unwrap_or_else(|_| {
        chrono::DateTime::parse_from_rfc3339("1970-01-01T00:00:00+00:00").unwrap()
    });
    let db = chrono::DateTime::parse_from_rfc3339(b).unwrap_or_else(|_| {
        chrono::DateTime::parse_from_rfc3339("1970-01-01T00:00:00+00:00").unwrap()
    });
    (db - da).num_seconds() as f64 / 86400.0
}

/// Add fractional days to an RFC3339 timestamp, returning RFC3339.
fn add_days(ts: &str, days: f64) -> String {
    let dt = chrono::DateTime::parse_from_rfc3339(ts).unwrap_or_else(|_| {
        chrono::DateTime::parse_from_rfc3339("1970-01-01T00:00:00+00:00").unwrap()
    });
    let nd = dt + chrono::TimeDelta::try_seconds((days * 86400.0) as i64).unwrap_or_default();
    nd.to_rfc3339()
}
