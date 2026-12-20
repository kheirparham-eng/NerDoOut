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

    let headers = if input.has_header {
        Some(
            rdr.headers()
                .map_err(|e| crate::error::AppError::Import(format!("CSV header error: {e}")))?
                .clone(),
        )
    } else {
        None
    };

    let front_idx = headers
        .as_ref()
        .and_then(|h| h.iter().position(|c| c.trim() == input.front_column.trim()));
    let back_idx = headers
        .as_ref()
        .and_then(|h| h.iter().position(|c| c.trim() == input.back_column.trim()));

    // If no headers, allow numeric column indices ("0", "1", ...)
    let front_idx = front_idx.or_else(|| input.front_column.trim().parse::<usize>().ok());
    let back_idx = back_idx.or_else(|| input.back_column.trim().parse::<usize>().ok());

    let (front_idx, back_idx) = match (front_idx, back_idx) {
        (Some(f), Some(b)) => (f, b),
        _ => {
            return Err(crate::error::AppError::Import(
                "Could not map CSV columns. Provide header names or 0-based column indices.".into(),
            ))
        }
    };

    let mut imported = 0usize;
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| crate::error::AppError::Db(e))?;

    for result in rdr.records() {
        let record = result
            .map_err(|e| crate::error::AppError::Import(format!("CSV parse error: {e}")))?;
        let front = record.get(front_idx).unwrap_or("").trim().to_string();
        let back = record.get(back_idx).unwrap_or("").trim().to_string();

        if front.is_empty() && back.is_empty() {
            continue;
        }
        if front.is_empty() {
            return Err(crate::error::AppError::Import(
                "A row is missing front content".into(),
            ));
        }

        crate::db::dao::CardDao::create(
            &tx,
            &crate::db::models::NewCard {
                deck_id,
                front,
                back,
            },
        )?;
        imported += 1;
    }

    tx.commit().map_err(|e| crate::error::AppError::Db(e))?;
    Ok(imported)
}
