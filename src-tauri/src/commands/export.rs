use crate::db::dao::{CardDao, DeckDao};
use crate::error::Result;
use crate::AppState;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ExportCsvInput {
    pub file_path: String,
    pub deck_id: Option<i64>,
}

#[tauri::command]
pub fn export_csv(
    state: tauri::State<'_, AppState>,
    input: ExportCsvInput,
) -> Result<usize> {
    let conn = state.open_conn()?;
    let cards = match input.deck_id {
        Some(id) => CardDao::list_by_deck(&conn, id)?,
        None => {
            let mut all = Vec::new();
            for deck in DeckDao::full_list(&conn)? {
                all.extend(CardDao::list_by_deck(&conn, deck.id)?);
            }
            all
        }
    };

    let mut wtr = csv::Writer::from_path(std::path::Path::new(&input.file_path))
        .map_err(|e| crate::error::AppError::Export(format!("cannot create CSV: {e}")))?;

    wtr.write_record(["id", "deck_id", "front", "back", "due"])
        .map_err(|e| crate::error::AppError::Export(format!("CSV write error: {e}")))?;

    let mut count = 0usize;
    for c in cards {
        wtr.write_record(&[
            c.id.to_string(),
            c.deck_id.to_string(),
            c.front,
            c.back,
            c.due,
        ])
        .map_err(|e| crate::error::AppError::Export(format!("CSV write error: {e}")))?;
        count += 1;
    }
    wtr.flush().map_err(|e| crate::error::AppError::Export(e.to_string()))?;
    Ok(count)
}
