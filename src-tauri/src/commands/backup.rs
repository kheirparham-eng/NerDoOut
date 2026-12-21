use crate::db::{BackupDao, SettingsDao};
use crate::error::Result;
use crate::AppState;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::Digest;

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupResource {
    pub id: i64,
    pub filename: String,
    pub path: String,
    pub created_at: String,
    pub btype: String,
    pub size_bytes: i64,
    pub checksum: String,
}

#[tauri::command]
pub fn list_backups(state: tauri::State<'_, AppState>) -> Result<Vec<BackupResource>> {
    let conn = state.open_conn()?;
    let backups = BackupDao::list(&conn)?;
    Ok(backups
        .into_iter()
        .map(|b| BackupResource {
            id: b.id,
            filename: b.filename,
            path: b.path,
            created_at: b.created_at,
            btype: b.btype,
            size_bytes: b.size_bytes,
            checksum: b.checksum,
        })
        .collect())
}

#[derive(Debug, Deserialize)]
pub struct CreateBackupInput {
    pub btype: Option<String>,
    pub destination: Option<String>,
}

#[tauri::command]
pub fn create_backup(
    state: tauri::State<'_, AppState>,
    input: CreateBackupInput,
) -> Result<BackupResource> {
    let conn = state.open_conn()?;
    let btype = input.btype.unwrap_or_else(|| "manual".to_string());

    // Determine destination directory.
    let dest_dir = if let Some(d) = input.destination {
        std::path::PathBuf::from(d)
    } else {
        // Default backups dir next to the database.
        let db_path = state.db_path.clone();
        db_path.parent().unwrap_or(std::path::Path::new(".")).join("backups")
    };
    std::fs::create_dir_all(&dest_dir)
        .map_err(|e| crate::error::AppError::Io(e))?;

    let filename = format!("nerdout-backup-{}.db", chrono::Utc::now().format("%Y%m%d-%H%M%S"));
    let dest_path = dest_dir.join(&filename);

    // Copy the SQLite file.
    std::fs::copy(&state.db_path, &dest_path)
        .map_err(|e| crate::error::AppError::Backup(format!("failed to copy database: {e}")))?;

    let metadata = std::fs::metadata(&dest_path)
        .map_err(|e| crate::error::AppError::Io(e))?;
    let size_bytes = metadata.len();

    // SHA-256 checksum.
    let digest = {
        let mut hasher = sha2::Sha256::new();
        use std::io::Read;
        let mut file = std::fs::File::open(&dest_path)
            .map_err(|e| crate::error::AppError::Io(e))?;
        let mut buf = [0u8; 8192];
        loop {
            let n = file.read(&mut buf).map_err(|e| crate::error::AppError::Io(e))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        hasher.finalize()
    };
    let checksum = format!("{:x}", digest);

    let backup_id = BackupDao::insert(
        &conn,
        &filename,
        dest_path.to_str().unwrap_or(""),
        &btype,
        size_bytes as i64,
        &checksum,
    )?;

    Ok(BackupResource {
        id: backup_id,
        filename,
        path: dest_path.to_string_lossy().to_string(),
        created_at: now_utc(),
        btype,
        size_bytes: size_bytes as i64,
        checksum,
    })
}

#[derive(Debug, Deserialize)]
pub struct RestoreBackupInput {
    pub backup_id: i64,
}

#[tauri::command]
pub fn restore_backup(
    state: tauri::State<'_, AppState>,
    input: RestoreBackupInput,
) -> Result<()> {
    let conn = state.open_conn()?;
    let backups = BackupDao::list(&conn)?;
    let backup = backups
        .into_iter()
        .find(|b| b.id == input.backup_id)
        .ok_or_else(|| crate::error::AppError::NotFound(format!("backup {}", input.backup_id)))?;

    let src = std::path::Path::new(&backup.path);
    if !src.exists() {
        return Err(crate::error::AppError::Backup("Backup file not found on disk".into()));
    }

    // Replace the live database file with the backup copy.
    // To avoid file-lock issues, we copy over the existing db path.
    std::fs::copy(src, &state.db_path).map_err(|e| {
        crate::error::AppError::Backup(format!("failed to restore database: {e}"))
    })?;

    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct SetBackupLocationInput {
    pub path: String,
}

#[tauri::command]
pub fn set_backup_location(
    state: tauri::State<'_, AppState>,
    input: SetBackupLocationInput,
) -> Result<()> {
    let conn = state.open_conn()?;
    // Ensure the directory exists.
    std::fs::create_dir_all(&input.path).map_err(|e| crate::error::AppError::Io(e))?;
    SettingsDao::set(&conn, "backup_location", &input.path)
}

fn now_utc() -> String {
    chrono::Utc::now().to_rfc3339()
}
