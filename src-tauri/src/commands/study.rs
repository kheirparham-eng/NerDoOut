use crate::db::{CardDao, ReviewDao, SettingsDao};
use crate::error::Result;
use crate::{AppState, CardState};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct DueCardResource {
    pub id: i64,
    pub deck_id: i64,
    pub deck_name: String,
    pub front: String,
    pub back: String,
    pub due: String,
    pub state: i32,
    pub step: i32,
}

#[derive(Debug, Deserialize)]
pub struct GetDueCardsInput {
    pub deck_id: Option<i64>,
    pub limit: Option<i32>,
}

#[tauri::command]
pub fn get_due_cards(
    state: tauri::State<'_, AppState>,
    input: GetDueCardsInput,
) -> Result<Vec<DueCardResource>> {
    let conn = state.open_conn()?;
    let limit = input.limit.unwrap_or(50);

    // Respect the daily limits configured in Settings.
    let review_limit = SettingsDao::get_i32(&conn, "daily_review_limit", 200)? as i64;
    let new_limit = SettingsDao::get_i32(&conn, "daily_new_limit", 20)? as i64;
    let reviews_today = ReviewDao::count_today(&conn)?;
    let remaining_reviews = (review_limit - reviews_today).max(0);
    let effective = (limit as i64).min(remaining_reviews);
    if effective == 0 {
        return Ok(Vec::new());
    }

    // Fetch extra slots for new cards that the new-card limit may filter out.
    let mut new_used = ReviewDao::count_new_introduced_today(&conn)?;
    let new_slots = (new_limit - new_used).max(0);
    let fetch_limit = (effective + new_slots).min(1000) as i32;
    let due = CardDao::due_cards(&conn, input.deck_id, fetch_limit)?;

    let mut filtered = Vec::with_capacity(due.len());
    for c in due {
        if c.state == CardState::New {
            if new_used >= new_limit {
                continue;
            }
            new_used += 1;
        }
        filtered.push(c);
    }
    filtered.truncate(effective as usize);

    Ok(filtered
        .into_iter()
        .map(|c| DueCardResource {
            id: c.id,
            deck_id: c.deck_id,
            deck_name: c.deck_name,
            front: c.front,
            back: c.back,
            due: c.due,
            state: c.state.as_i32(),
            step: c.step,
        })
        .collect())
}

#[derive(Debug, Deserialize)]
pub struct RecordReviewInput {
    pub card_id: i64,
    pub rating: i32,
    pub duration_ms: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecordReviewOutput {
    pub next_difficulty: f64,
    pub next_stability: f64,
    pub interval_days: f64,
    pub due_days: f64,
}

#[tauri::command]
pub fn record_review(
    state: tauri::State<'_, AppState>,
    input: RecordReviewInput,
) -> Result<RecordReviewOutput> {
    if !(1..=4).contains(&input.rating) {
        return Err(crate::error::AppError::Validation("Invalid rating".into()));
    }
    let conn = state.open_conn()?;
    let scheduling = crate::services::study::record_review(
        &conn,
        input.card_id,
        input.rating,
        input.duration_ms,
    )?;
    Ok(RecordReviewOutput {
        next_difficulty: scheduling.next_difficulty,
        next_stability: scheduling.next_stability,
        interval_days: scheduling.interval_days,
        due_days: scheduling.due_days,
    })
}

/// Dashboard aggregate counts.
#[derive(Debug, Serialize, Deserialize)]
pub struct DashboardCounts {
    pub due: i64,
    pub new_: i64,
    pub learning: i64,
    pub total_cards: i64,
    pub total_reviews: i64,
}

#[tauri::command]
pub fn dashboard_counts(state: tauri::State<'_, AppState>) -> Result<DashboardCounts> {
    let conn = state.open_conn()?;
    let due = CardDao::count_due(&conn)?;
    let new_ = CardDao::count_new(&conn)?;
    let learning = CardDao::count_learning(&conn)?;
    let total_cards: i64 = conn.query_row(
        "SELECT COUNT(*) FROM cards WHERE deleted = 0",
        [],
        |row| row.get(0),
    )?;
    let total_reviews = ReviewDao::total_reviews(&conn)?;
    Ok(DashboardCounts {
        due,
        new_: new_,
        learning,
        total_cards,
        total_reviews,
    })
}
