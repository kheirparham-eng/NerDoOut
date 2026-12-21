use crate::error::Result;
use rusqlite::{params, Connection};

pub struct SettingsDao;

impl SettingsDao {
    pub fn get(conn: &Connection, key: &str) -> Result<Option<String>> {
        let row: std::result::Result<String, rusqlite::Error> = conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            [key],
            |row| row.get(0),
        );
        match row {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn set(conn: &Connection, key: &str, value: &str) -> Result<()> {
        conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_bool(conn: &Connection, key: &str) -> Result<bool> {
        Ok(Self::get(conn, key)?.map(|v| v == "true" || v == "1").unwrap_or(false))
    }

    pub fn set_bool(conn: &Connection, key: &str, value: bool) -> Result<()> {
        Self::set(conn, key, &value.to_string())
    }

    pub fn get_i32(conn: &Connection, key: &str, default: i32) -> Result<i32> {
        Ok(Self::get(conn, key)?
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(default))
    }

    pub fn set_i32(conn: &Connection, key: &str, value: i32) -> Result<()> {
        Self::set(conn, key, &value.to_string())
    }

    pub fn get_f64(conn: &Connection, key: &str, default: f64) -> Result<f64> {
        Ok(Self::get(conn, key)?
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite())
            .unwrap_or(default))
    }
}
