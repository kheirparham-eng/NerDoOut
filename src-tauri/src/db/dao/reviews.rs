use crate::db::models::{NewReview, Review};
use crate::error::Result;
use crate::{now_utc, Rating};
use rusqlite::Connection;

pub struct ReviewDao;

impl ReviewDao {
    pub fn insert(conn: &Connection, review: &NewReview) -> Result<i64> {
        conn.execute(
            "INSERT INTO reviews (card_id, rating, reviewed_at, interval_before, interval_after,
                    stability_before, stability_after, difficulty_before, difficulty_after,
                    due_before, due_after, review_duration_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            &[
                &review.card_id,
                &review.rating.as_i32(),
                &review.reviewed_at,
                &review.interval_before,
                &review.interval_after,
                &review.stability_before,
                &review.stability_after,
                &review.difficulty_before,
                &review.difficulty_after,
                &review.due_before,
                &review.due_after,
                &review.review_duration_ms,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn history_for_card(conn: &Connection, card_id: i64) -> Result<Vec<Review>> {
        let mut stmt = conn.prepare(
            "SELECT id, card_id, rating, reviewed_at, interval_before, interval_after,
                    stability_before, stability_after, difficulty_before, difficulty_after,
                    due_before, due_after, review_duration_ms
             FROM reviews WHERE card_id = ?1 ORDER BY reviewed_at DESC",
        )?;
        let rows = stmt.query_map([card_id], |row| {
            Ok(Review {
                id: Some(row.get(0)?),
                card_id: row.get(1)?,
                rating: Rating::from(row.get::<_, i32>(2)?),
                reviewed_at: row.get(3)?,
                interval_before: row.get(4)?,
                interval_after: row.get(5)?,
                stability_before: row.get(6)?,
                stability_after: row.get(7)?,
                difficulty_before: row.get(8)?,
                difficulty_after: row.get(9)?,
                due_before: row.get(10)?,
                due_after: row.get(11)?,
                review_duration_ms: row.get(12)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn all_reviews(conn: &Connection) -> Result<Vec<Review>> {
        let mut stmt = conn.prepare(
            "SELECT id, card_id, rating, reviewed_at, interval_before, interval_after,
                    stability_before, stability_after, difficulty_before, difficulty_after,
                    due_before, due_after, review_duration_ms
             FROM reviews ORDER BY reviewed_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Review {
                id: Some(row.get(0)?),
                card_id: row.get(1)?,
                rating: Rating::from(row.get::<_, i32>(2)?),
                reviewed_at: row.get(3)?,
                interval_before: row.get(4)?,
                interval_after: row.get(5)?,
                stability_before: row.get(6)?,
                stability_after: row.get(7)?,
                difficulty_before: row.get(8)?,
                difficulty_after: row.get(9)?,
                due_before: row.get(10)?,
                due_after: row.get(11)?,
                review_duration_ms: row.get(12)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn reviews_by_day(conn: &Connection, days: i64) -> Result<Vec<(String, i64)>> {
        let mut stmt = conn.prepare(
            "SELECT date(reviewed_at) AS day, COUNT(*) AS cnt
             FROM reviews
             WHERE reviewed_at >= datetime('now', ?1 || ' days')
             GROUP BY day
             ORDER BY day ASC",
        )?;
        let rows = stmt.query_map([&format!("-{}", days)], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        Ok(out)
    }

    pub fn total_reviews(conn: &Connection) -> Result<i64> {
        let v: i64 = conn.query_row("SELECT COUNT(*) FROM reviews", [], |row| row.get(0))?;
        Ok(v)
    }
}
