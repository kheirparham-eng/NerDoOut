use crate::{CardState, Rating, Timestamp};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deck {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub parent_deck_id: Option<i64>,
    pub sort_order: i32,
    pub archived: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Card {
    pub id: i64,
    pub deck_id: i64,
    pub front: String,
    pub back: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub due: Timestamp,
    pub interval: f64,
    pub stability: f64,
    pub difficulty: f64,
    pub stability_fast: f64,
    pub reps: i32,
    pub lapses: i32,
    pub state: CardState,
    pub step: i32,
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    pub id: Option<i64>,
    pub card_id: i64,
    pub rating: Rating,
    pub reviewed_at: Timestamp,
    pub interval_before: f64,
    pub interval_after: f64,
    pub stability_before: f64,
    pub stability_after: f64,
    pub difficulty_before: f64,
    pub difficulty_after: f64,
    pub due_before: Timestamp,
    pub due_after: Timestamp,
    pub review_duration_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewCard {
    pub deck_id: i64,
    pub front: String,
    pub back: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewReview {
    pub card_id: i64,
    pub rating: Rating,
    pub reviewed_at: Timestamp,
    pub interval_before: f64,
    pub interval_after: f64,
    pub stability_before: f64,
    pub stability_after: f64,
    pub difficulty_before: f64,
    pub difficulty_after: f64,
    pub due_before: Timestamp,
    pub due_after: Timestamp,
    pub review_duration_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DueCard {
    pub id: i64,
    pub deck_id: i64,
    pub deck_name: String,
    pub front: String,
    pub back: String,
    pub due: Timestamp,
    pub state: CardState,
    pub step: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckStats {
    pub id: i64,
    pub name: String,
    pub card_count: i64,
    pub due_count: i64,
    pub new_count: i64,
    pub learning_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupMeta {
    pub id: i64,
    pub filename: String,
    pub path: String,
    pub created_at: Timestamp,
    pub btype: String,
    pub size_bytes: i64,
    pub checksum: String,
}
