use crate::error::Result;
use crate::AppState;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ImportCsvInput {
    pub file_path: String,
    pub deck_name: String,
    pub front_column: String,
    pub back_column: String,
    pub has_header: bool,
}

#[tauri::command]
pub fn import_csv(
    state: tauri::State<'_, AppState>,
    input: ImportCsvInput,
) -> Result<usize> {
    let conn = state.open_conn()?;
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(input.has_header)
        .from_path(std::path::Path::new(&input.file_path))
        .map_err(|e| crate::error::AppError::Import(format!("cannot open CSV: {e}")))?;

    // Ensure deck exists.
    let deck_id = {
        let decks = crate::db::dao::DeckDao::full_list(&conn)?;
        match decks.iter().find(|d| d.name == input.deck_name) {
            Some(d) => d.id,
            None => crate::db::dao::DeckDao::create(&conn, &input.deck_name, None)?,
        }
    };

    let mut imported = 0usize;
    let tx = conn.transaction().map_err(|e| crate::error::AppError::Db(e))?;

    for result in rdr.records() {
        let record = result.map_err(|e| crate::error::AppError::Import(format!("CSV parse error: {e}")))?;
        let front = record
            .iter()
            .position(|f| f == &input.front_column)
            .and_then(|i| record.get(i))
            .unwrap_or("")
            .to_string();
        let back = record
            .iter()
            .position(|f| f == &input.back_column)
            .and_then(|i| record.get(i))
            .unwrap_or("")
            .to_string();

        if front.trim().is_empty() && back.trim().is_empty() {
            continue; // skip blank rows
        }
        if front.trim().is_empty() {
            return Err(crate::error::AppError::Import(
                "A row is missing front content".into(),
            ));
        }

        crate::db::dao::CardDao::create(
            &tx,
            &crate::db::models::NewCard {
                deck_id,
                front: front.trim().to_string(),
                back: back.trim().to_string(),
            },
        )?;
        imported += 1;
    }

    tx.commit().map_err(|e| crate::error::AppError::Db(e))?;
    Ok(imported)
}
