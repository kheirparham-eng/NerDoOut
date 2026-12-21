use crate::db::{CardDao, ReviewDao, SettingsDao};
use crate::domain::fsrs::{schedule, CardMemoryState, SchedulingResult};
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

    // A card is "new" until it has been reviewed once (and has a real state).
    let previous = if card.reps == 0 || card.stability <= 0.0 || card.difficulty <= 0.0 {
        None
    } else {
        Some(CardMemoryState {
            stability: card.stability,
            difficulty: card.difficulty,
            stability_fast: card.stability_fast,
        })
    };

    // Days elapsed since this card's last review.
    let days_elapsed = match &previous {
        None => 0.0,
        Some(_) => {
            let last = ReviewDao::last_review_at(&tx, card_id)?
                .unwrap_or_else(|| card.updated_at.clone());
            days_between(&last, &now_utc()).max(0.0)
        }
    };

    let desired_retention = SettingsDao::get_f64(&tx, "desired_retention", 0.9)?;
    let scheduling = schedule(previous, desired_retention as f32, days_elapsed as f32, rating)?;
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
            stability_fast = ?5, reps = reps + 1, state = ?6, step = ?7,
            lapses = lapses + CASE WHEN ?8 = 1 AND ?9 = 2 THEN 1 ELSE 0 END,
            updated_at = ?10
         WHERE id = ?11 AND deleted = 0",
        rusqlite::params![
            new_due,
            scheduling.interval_days,
            scheduling.next_stability,
            scheduling.next_difficulty,
            scheduling.next_stability_fast,
            new_state,
            new_step,
            rating,
            card.state.as_i32(),
            now,
            card_id,
        ],
    )?;

    // Insert review history.
    let review = crate::db::models::NewReview {
        card_id,
        rating: rating_enum,
        reviewed_at: now,
        interval_before: card.interval,
        interval_after: scheduling.interval_days,
        stability_before: card.stability,
        stability_after: scheduling.next_stability,
        difficulty_before: card.difficulty,
        difficulty_after: scheduling.next_difficulty,
        due_before: card.due.clone(),
        due_after: new_due,
        review_duration_ms: duration_ms,
    };
    ReviewDao::insert(&tx, &review)?;

    tx.commit()?;
    Ok(scheduling)
}

/// Days between two RFC3339 timestamps (fractional).
fn days_between(a: &str, b: &str) -> f64 {
    let da = parse_ts(a);
    let db = parse_ts(b);
    (db - da).num_seconds() as f64 / 86400.0
}

/// Add fractional days to an RFC3339 timestamp, returning RFC3339.
fn add_days(ts: &str, days: f64) -> String {
    let delta = chrono::TimeDelta::try_seconds((days * 86400.0).round() as i64)
        .unwrap_or_else(chrono::TimeDelta::zero);
    (parse_ts(ts) + delta).to_rfc3339()
}

fn parse_ts(ts: &str) -> chrono::DateTime<chrono::FixedOffset> {
    chrono::DateTime::parse_from_rfc3339(ts).unwrap_or_else(|_| {
        chrono::DateTime::parse_from_rfc3339("1970-01-01T00:00:00+00:00").unwrap()
    })
}
