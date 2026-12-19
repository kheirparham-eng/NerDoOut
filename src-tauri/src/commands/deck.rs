use crate::db::dao::DeckDao;
use crate::error::Result;
use crate::AppState;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct DeckResource {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub card_count: i64,
    pub due_count: i64,
    pub new_count: i64,
    pub learning_count: i64,
}

#[tauri::command]
pub fn list_decks(state: tauri::State<'_, AppState>) -> Result<Vec<DeckResource>> {
    let conn = state.open_conn()?;
    let stats = DeckDao::list(&conn)?;
    Ok(stats
        .into_iter()
        .map(|s| DeckResource {
            id: s.id,
            name: s.name,
            description: None,
            card_count: s.card_count,
            due_count: s.due_count,
            new_count: s.new_count,
            learning_count: s.learning_count,
        })
        .collect())
}

#[derive(Debug, Deserialize)]
pub struct CreateDeckInput {
    pub name: String,
    pub description: Option<String>,
}

#[tauri::command]
pub fn create_deck(
    state: tauri::State<'_, AppState>,
    input: CreateDeckInput,
) -> Result<i64> {
    if input.name.trim().is_empty() {
        return Err(crate::error::AppError::Validation("Deck name is required".into()));
    }
    let conn = state.open_conn()?;
    DeckDao::create(&conn, input.name.trim(), input.description.as_deref())
}

#[derive(Debug, Deserialize)]
pub struct RenameDeckInput {
    pub id: i64,
    pub name: String,
}

#[tauri::command]
pub fn rename_deck(
    state: tauri::State<'_, AppState>,
    input: RenameDeckInput,
) -> Result<()> {
    if input.name.trim().is_empty() {
        return Err(crate::error::AppError::Validation("Deck name is required".into()));
    }
    let conn = state.open_conn()?;
    DeckDao::rename(&conn, input.id, input.name.trim())
}

#[derive(Debug, Deserialize)]
pub struct DeleteDeckInput {
    pub id: i64,
}

#[tauri::command]
pub fn delete_deck(
    state: tauri::State<'_, AppState>,
    input: DeleteDeckInput,
) -> Result<()> {
    let conn = state.open_conn()?;
    DeckDao::delete(&conn, input.id)
}

#[tauri::command]
pub fn get_deck(state: tauri::State<'_, AppState>, id: i64) -> Result<Option<crate::db::models::Deck>> {
    let conn = state.open_conn()?;
    DeckDao::get(&conn, id)
}
