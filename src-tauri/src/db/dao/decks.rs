use crate::db::models::{Deck, DeckStats};
use crate::error::Result;
use crate::now_utc;
use rusqlite::{params, Connection};

pub struct DeckDao;

impl DeckDao {
    pub fn list(conn: &Connection) -> Result<Vec<DeckStats>> {
        let mut stmt = conn.prepare(
            "SELECT d.id, d.name,
                    COUNT(c.id) AS card_count,
                    SUM(CASE WHEN c.deleted = 0 AND c.state = 0 AND c.due <= strftime('%Y-%m-%dT%H:%M:%S', 'now') THEN 1 ELSE 0 END) AS due_count,
                    SUM(CASE WHEN c.deleted = 0 AND c.state = 0 THEN 1 ELSE 0 END) AS new_count,
                    SUM(CASE WHEN c.deleted = 0 AND c.state = 1 THEN 1 ELSE 0 END) AS learning_count
             FROM decks d
             LEFT JOIN cards c ON c.deck_id = d.id AND c.deleted = 0
             WHERE d.archived = 0
             GROUP BY d.id
             ORDER BY d.sort_order ASC, d.name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(DeckStats {
                id: row.get(0)?,
                name: row.get(1)?,
                card_count: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
                due_count: row.get::<_, Option<i64>>(3)?.unwrap_or(0),
                new_count: row.get::<_, Option<i64>>(4)?.unwrap_or(0),
                learning_count: row.get::<_, Option<i64>>(5)?.unwrap_or(0),
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn search(conn: &Connection, query: &str) -> Result<Vec<DeckStats>> {
        let like = format!("%{}%", query);
        let mut stmt = conn.prepare(
            "SELECT d.id, d.name,
                    COUNT(c.id) AS card_count,
                    SUM(CASE WHEN c.deleted = 0 AND c.state = 0 AND c.due <= strftime('%Y-%m-%dT%H:%M:%S', 'now') THEN 1 ELSE 0 END) AS due_count,
                    SUM(CASE WHEN c.deleted = 0 AND c.state = 0 THEN 1 ELSE 0 END) AS new_count,
                    SUM(CASE WHEN c.deleted = 0 AND c.state = 1 THEN 1 ELSE 0 END) AS learning_count
             FROM decks d
             LEFT JOIN cards c ON c.deck_id = d.id AND c.deleted = 0
             WHERE d.archived = 0 AND d.name LIKE ?1
             GROUP BY d.id
             ORDER BY d.sort_order ASC, d.name ASC",
        )?;
        let rows = stmt.query_map([&like], |row| {
            Ok(DeckStats {
                id: row.get(0)?,
                name: row.get(1)?,
                card_count: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
                due_count: row.get::<_, Option<i64>>(3)?.unwrap_or(0),
                new_count: row.get::<_, Option<i64>>(4)?.unwrap_or(0),
                learning_count: row.get::<_, Option<i64>>(5)?.unwrap_or(0),
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get(conn: &Connection, id: i64) -> Result<Option<Deck>> {
        let mut stmt = conn.prepare(
            "SELECT id, name, description, created_at, updated_at, parent_deck_id, sort_order, archived
             FROM decks WHERE id = ?1",
        )?;
        let row = stmt.query_row([id], |row| {
            Ok(Deck {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
                parent_deck_id: row.get(5)?,
                sort_order: row.get(6)?,
                archived: row.get::<_, i32>(7)? != 0,
            })
        });
        match row {
            Ok(d) => Ok(Some(d)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn create(conn: &Connection, name: &str, description: Option<&str>) -> Result<i64> {
        let now = now_utc();
        conn.execute(
            "INSERT INTO decks (name, description, created_at, updated_at, sort_order, archived)
             VALUES (?1, ?2, ?3, ?4, (SELECT COALESCE(MAX(sort_order), 0) + 1 FROM decks), 0)",
            params![name, description.unwrap_or(""), now, now],
        )?;
        let id = conn.last_insert_rowid();
        Ok(id)
    }

    pub fn rename(conn: &Connection, id: i64, name: &str) -> Result<()> {
        let now = now_utc();
        let rows = conn.execute(
            "UPDATE decks SET name = ?1, updated_at = ?2 WHERE id = ?3 AND archived = 0",
            params![name, now, id],
        )?;
        if rows == 0 {
            return Err(crate::error::AppError::NotFound(format!("deck {id}")));
        }
        Ok(())
    }

    pub fn delete(conn: &Connection, id: i64) -> Result<()> {
        // Soft-delete: archive the deck and mark its cards deleted.
        let now = now_utc();
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "UPDATE decks SET archived = 1, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        tx.execute(
            "UPDATE cards SET deleted = 1 WHERE deck_id = ?1",
            params![id],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn stats(conn: &Connection, id: i64) -> Result<Option<DeckStats>> {
        let mut stmt = conn.prepare(
            "SELECT d.id, d.name,
                    COUNT(c.id) AS card_count,
                    SUM(CASE WHEN c.deleted = 0 AND c.state = 0 AND c.due <= strftime('%Y-%m-%dT%H:%M:%S', 'now') THEN 1 ELSE 0 END) AS due_count,
                    SUM(CASE WHEN c.deleted = 0 AND c.state = 0 THEN 1 ELSE 0 END) AS new_count,
                    SUM(CASE WHEN c.deleted = 0 AND c.state = 1 THEN 1 ELSE 0 END) AS learning_count
             FROM decks d
             LEFT JOIN cards c ON c.deck_id = d.id AND c.deleted = 0
             WHERE d.id = ?1 AND d.archived = 0
             GROUP BY d.id",
        )?;
        let row = stmt.query_row([id], |row| {
            Ok(DeckStats {
                id: row.get(0)?,
                name: row.get(1)?,
                card_count: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
                due_count: row.get::<_, Option<i64>>(3)?.unwrap_or(0),
                new_count: row.get::<_, Option<i64>>(4)?.unwrap_or(0),
                learning_count: row.get::<_, Option<i64>>(5)?.unwrap_or(0),
            })
        });
        match row {
            Ok(s) => Ok(Some(s)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn full_list(conn: &Connection) -> Result<Vec<Deck>> {
        let mut stmt = conn.prepare(
            "SELECT id, name, description, created_at, updated_at, parent_deck_id, sort_order, archived
             FROM decks WHERE archived = 0 ORDER BY sort_order ASC, name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Deck {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
                parent_deck_id: row.get(5)?,
                sort_order: row.get(6)?,
                archived: row.get::<_, i32>(7)? != 0,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }
}
