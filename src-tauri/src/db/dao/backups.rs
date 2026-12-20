use crate::db::models;
use crate::error::Result;
use crate::now_utc;
use rusqlite::{params, Connection};

pub struct BackupDao;

impl BackupDao {
    pub fn insert(conn: &Connection, filename: &str, path: &str, btype: &str, size: i64, checksum: &str) -> Result<i64> {
        let now = now_utc();
        conn.execute(
            "INSERT INTO backups (filename, path, created_at, type, size_bytes, checksum)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![filename, path, now, btype, size, checksum],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list(conn: &Connection) -> Result<Vec<models::BackupMeta>> {
        let mut stmt = conn.prepare(
            "SELECT id, filename, path, created_at, type, size_bytes, checksum
             FROM backups ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(models::BackupMeta {
                id: row.get(0)?,
                filename: row.get(1)?,
                path: row.get(2)?,
                created_at: row.get(3)?,
                btype: row.get(4)?,
                size_bytes: row.get(5)?,
                checksum: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn delete_record(conn: &Connection, id: i64) -> Result<()> {
        let rows = conn.execute("DELETE FROM backups WHERE id = ?1", params![id])?;
        if rows == 0 {
            return Err(crate::error::AppError::NotFound(format!("backup {id}")));
        }
        Ok(())
    }
}
