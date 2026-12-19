use crate::db::dao::CardDao;
use crate::error::Result;
use crate::AppState;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CardResource {
    pub id: i64,
    pub deck_id: i64,
    pub front: String,
    pub back: String,
    pub due: String,
    pub state: i32,
}

#[derive(Debug, Deserialize)]
pub struct ListCardsInput {
    pub deck_id: i64,
}

#[tauri::command]
pub fn list_cards(
    state: tauri::State<'_, AppState>,
    input: ListCardsInput,
) -> Result<Vec<CardResource>> {
    let conn = state.open_conn()?;
    let cards = CardDao::list_by_deck(&conn, input.deck_id)?;
    Ok(cards
        .into_iter()
        .map(|c| CardResource {
            id: c.id,
            deck_id: c.deck_id,
            front: c.front,
            back: c.back,
            due: c.due,
            state: c.state.as_i32(),
        })
        .collect())
}

#[derive(Debug, Deserialize)]
pub struct CreateCardInput {
    pub deck_id: i64,
    pub front: String,
    pub back: String,
}

#[tauri::command]
pub fn create_card(
    state: tauri::State<'_, AppState>,
    input: CreateCardInput,
) -> Result<i64> {
    if input.front.trim().is_empty() {
        return Err(crate::error::AppError::Validation("Front is required".into()));
    }
    let conn = state.open_conn()?;
    CardDao::create(
        &conn,
        &crate::db::models::NewCard {
            deck_id: input.deck_id,
            front: input.front.trim().to_string(),
            back: input.back.trim().to_string(),
        },
    )
}

#[derive(Debug, Deserialize)]
pub struct UpdateCardInput {
    pub id: i64,
    pub front: String,
    pub back: String,
}

#[tauri::command]
pub fn update_card(
    state: tauri::State<'_, AppState>,
    input: UpdateCardInput,
) -> Result<()> {
    let conn = state.open_conn()?;
    CardDao::update_content(&conn, input.id, input.front.trim(), input.back.trim())
}

#[derive(Debug, Deserialize)]
pub struct DeleteCardInput {
    pub id: i64,
}

#[tauri::command]
pub fn delete_card(
    state: tauri::State<'_, AppState>,
    input: DeleteCardInput,
) -> Result<()> {
    let conn = state.open_conn()?;
    CardDao::delete(&conn, input.id)
}
