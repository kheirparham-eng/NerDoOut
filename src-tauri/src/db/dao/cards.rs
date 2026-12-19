use crate::db::models::{Card, DueCard, NewCard};
use crate::error::Result;
use crate::{now_utc, CardState};
use rusqlite::Connection;

pub struct CardDao;

impl CardDao {
    pub fn list_by_deck(conn: &Connection, deck_id: i64) -> Result<Vec<Card>> {
        let mut stmt = conn.prepare(
            "SELECT id, deck_id, front, back, created_at, updated_at, due, interval, stability,
                    difficulty, reps, lapses, state, step, deleted
             FROM cards WHERE deck_id = ?1 AND deleted = 0
             ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map([deck_id], |row| {
            Ok(Card {
                id: row.get(0)?,
                deck_id: row.get(1)?,
                front: row.get(2)?,
                back: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                due: row.get(6)?,
                interval: row.get(7)?,
                stability: row.get(8)?,
                difficulty: row.get(9)?,
                reps: row.get(10)?,
                lapses: row.get(11)?,
                state: CardState::from(row.get::<_, i32>(12)?),
                step: row.get(13)?,
                deleted: row.get::<_, i32>(14)? != 0,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get(conn: &Connection, id: i64) -> Result<Option<Card>> {
        let mut stmt = conn.prepare(
            "SELECT id, deck_id, front, back, created_at, updated_at, due, interval, stability,
                    difficulty, reps, lapses, state, step, deleted
             FROM cards WHERE id = ?1 AND deleted = 0",
        )?;
        let row = stmt.query_row([id], |row| {
            Ok(Card {
                id: row.get(0)?,
                deck_id: row.get(1)?,
                front: row.get(2)?,
                back: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                due: row.get(6)?,
                interval: row.get(7)?,
                stability: row.get(8)?,
                difficulty: row.get(9)?,
                reps: row.get(10)?,
                lapses: row.get(11)?,
                state: CardState::from(row.get::<_, i32>(12)?),
                step: row.get(13)?,
                deleted: row.get::<_, i32>(14)? != 0,
            })
        });
        match row {
            Ok(c) => Ok(Some(c)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn create(conn: &Connection, card: &NewCard) -> Result<i64> {
        let now = now_utc();
        conn.execute(
            "INSERT INTO cards (deck_id, front, back, created_at, updated_at, due, state, step)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, 0)",
            &[
                &card.deck_id,
                &card.front,
                &card.back,
                &now,
                &now,
                &now,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update_content(conn: &Connection, id: i64, front: &str, back: &str) -> Result<()> {
        let now = now_utc();
        let rows = conn.execute(
            "UPDATE cards SET front = ?1, back = ?2, updated_at = ?3 WHERE id = ?4 AND deleted = 0",
            &[front, back, &now, &id],
        )?;
        if rows == 0 {
            return Err(crate::error::AppError::NotFound(format!("card {id}")));
        }
        Ok(())
    }

    pub fn delete(conn: &Connection, id: i64) -> Result<()> {
        let rows = conn.execute(
            "UPDATE cards SET deleted = 1 WHERE id = ?1",
            &[&id],
        )?;
        if rows == 0 {
            return Err(crate::error::AppError::NotFound(format!("card {id}")));
        }
        Ok(())
    }

    /// Get cards due for review across all decks (or a specific deck), ordered by due date.
    pub fn due_cards(conn: &Connection, deck_id: Option<i64>, limit: i32) -> Result<Vec<DueCard>> {
        let (sql, params): (String, Vec<Box<dyn rusqlite::ToSql>>) = match deck_id {
            Some(d) => (
                "SELECT c.id, c.deck_id, d.name, c.front, c.back, c.due, c.state, c.step
                 FROM cards c
                 JOIN decks d ON d.id = c.deck_id
                 WHERE c.deleted = 0 AND d.archived = 0 AND c.deck_id = ?1
                   AND c.state IN (0,1,2) AND c.due <= datetime('now')
                 ORDER BY c.due ASC
                 LIMIT ?2".to_string(),
                vec![Box::new(d) as Box<dyn rusqlite::ToSql>, Box::new(limit) as Box<dyn rusqlite::ToSql>],
            ),
            None => (
                "SELECT c.id, c.deck_id, d.name, c.front, c.back, c.due, c.state, c.step
                 FROM cards c
                 JOIN decks d ON d.id = c.deck_id
                 WHERE c.deleted = 0 AND d.archived = 0 AND c.state IN (0,1,2) AND c.due <= datetime('now')
                 ORDER BY c.due ASC
                 LIMIT ?1".to_string(),
                vec![Box::new(limit) as Box<dyn rusqlite::ToSql>],
            ),
        };

        let mut stmt = conn.prepare(&sql)?;
        // rusqlite query_map needs a slice of ToSql; build dynamically is awkward.
        // Simplify: use two separate prepares.
        drop(stmt);
        Ok(Self::due_cards_prepared(conn, deck_id, limit)?)
    }

    fn due_cards_prepared(conn: &Connection, deck_id: Option<i64>, limit: i32) -> Result<Vec<DueCard>> {
        match deck_id {
            Some(d) => {
                let mut stmt = conn.prepare(
                    "SELECT c.id, c.deck_id, d.name, c.front, c.back, c.due, c.state, c.step
                     FROM cards c
                     JOIN decks d ON d.id = c.deck_id
                     WHERE c.deleted = 0 AND d.archived = 0 AND c.deck_id = ?1
                       AND c.state IN (0,1,2) AND c.due <= datetime('now')
                     ORDER BY c.due ASC
                     LIMIT ?2",
                )?;
                let rows = stmt.query_map([d, limit], |row| {
                    Ok(DueCard {
                        id: row.get(0)?,
                        deck_id: row.get(1)?,
                        deck_name: row.get(2)?,
                        front: row.get(3)?,
                        back: row.get(4)?,
                        due: row.get(5)?,
                        state: CardState::from(row.get::<_, i32>(6)?),
                        step: row.get(7)?,
                    })
                })?;
                let mut out = Vec::new();
                for r in rows { out.push(r?); }
                Ok(out)
            }
            None => {
                let mut stmt = conn.prepare(
                    "SELECT c.id, c.deck_id, d.name, c.front, c.back, c.due, c.state, c.step
                     FROM cards c
                     JOIN decks d ON d.id = c.deck_id
                     WHERE c.deleted = 0 AND d.archived = 0 AND c.state IN (0,1,2) AND c.due <= datetime('now')
                     ORDER BY c.due ASC
                     LIMIT ?1",
                )?;
                let rows = stmt.query_map([limit], |row| {
                    Ok(DueCard {
                        id: row.get(0)?,
                        deck_id: row.get(1)?,
                        deck_name: row.get(2)?,
                        front: row.get(3)?,
                        back: row.get(4)?,
                        due: row.get(5)?,
                        state: CardState::from(row.get::<_, i32>(6)?),
                        step: row.get(7)?,
                    })
                })?;
                let mut out = Vec::new();
                for r in rows { out.push(r?); }
                Ok(out)
            }
        }
    }

    pub fn count_new(conn: &Connection) -> Result<i64> {
        let v: i64 = conn.query_row(
            "SELECT COUNT(*) FROM cards WHERE deleted = 0 AND state = 0 AND due <= datetime('now')",
            [], |row| row.get(0),
        )?;
        Ok(v)
    }

    pub fn count_learning(conn: &Connection) -> Result<i64> {
        let v: i64 = conn.query_row(
            "SELECT COUNT(*) FROM cards WHERE deleted = 0 AND state = 1",
            [], |row| row.get(0),
        )?;
        Ok(v)
    }

    pub fn count_due(conn: &Connection) -> Result<i64> {
        let v: i64 = conn.query_row(
            "SELECT COUNT(*) FROM cards WHERE deleted = 0 AND state IN (0,1,2) AND due <= datetime('now')",
            [], |row| row.get(0),
        )?;
        Ok(v)
    }
}
