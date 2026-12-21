use crate::db::{CardDao, ReviewDao};
use crate::error::Result;
use crate::AppState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct DayCount {
    pub day: String,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RatingCount {
    pub rating: i32,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StatisticsResource {
    pub total_cards: i64,
    pub total_reviews: i64,
    pub due_today: i64,
    pub new_cards: i64,
    pub learning: i64,
    /// Cards with an interval of 21+ days (mature).
    pub mature: i64,
    /// Reviewed cards with an interval below 21 days (young).
    pub young: i64,
    /// Average interval across reviewed cards, in days.
    pub avg_interval_days: f64,
    /// Reviews per day for the last `days` days (days without reviews omitted).
    pub reviews_by_day: Vec<DayCount>,
    /// Review counts per rating (1 = Again … 4 = Easy); missing ratings omitted.
    pub rating_counts: Vec<RatingCount>,
}

/// Aggregated study statistics for the Statistics page.
#[tauri::command]
pub fn get_statistics(state: tauri::State<'_, AppState>) -> Result<StatisticsResource> {
    let conn = state.open_conn()?;

    let total_cards: i64 =
        conn.query_row("SELECT COUNT(*) FROM cards WHERE deleted = 0", [], |r| r.get(0))?;
    let total_reviews = ReviewDao::total_reviews(&conn)?;
    let due_today = CardDao::count_due(&conn)?;
    let new_cards: i64 = conn.query_row(
        "SELECT COUNT(*) FROM cards WHERE deleted = 0 AND state = 0",
        [],
        |r| r.get(0),
    )?;
    let learning = CardDao::count_learning(&conn)?;
    let mature: i64 = conn.query_row(
        "SELECT COUNT(*) FROM cards WHERE deleted = 0 AND reps > 0 AND interval >= 21",
        [],
        |r| r.get(0),
    )?;
    let young: i64 = conn.query_row(
        "SELECT COUNT(*) FROM cards WHERE deleted = 0 AND reps > 0 AND interval < 21",
        [],
        |r| r.get(0),
    )?;
    let avg_interval_days: f64 = conn.query_row(
        "SELECT COALESCE(AVG(interval), 0) FROM cards WHERE deleted = 0 AND reps > 0",
        [],
        |r| r.get(0),
    )?;

    let reviews_by_day = ReviewDao::reviews_by_day(&conn, 30)?
        .into_iter()
        .map(|(day, count)| DayCount { day, count })
        .collect();
    let rating_counts = ReviewDao::rating_counts(&conn)?
        .into_iter()
        .map(|(rating, count)| RatingCount { rating, count })
        .collect();

    Ok(StatisticsResource {
        total_cards,
        total_reviews,
        due_today,
        new_cards,
        learning,
        mature,
        young,
        avg_interval_days,
        reviews_by_day,
        rating_counts,
    })
}
