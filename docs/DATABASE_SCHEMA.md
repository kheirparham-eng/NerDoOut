# NerDOut — Database Schema (SQLite)

## Design Principles
- Single local SQLite file per user profile/app data directory.
- Foreign keys enforced (`PRAGMA foreign_keys = ON`).
- All mutating operations wrapped in transactions.
- Versioned migrations stored as SQL files; applied on startup via `PRAGMA user_version`.

## Tables

### 1. `meta` (schema version)
```sql
CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
-- Stores schema_version under key 'schema_version'
```

### 2. `decks`
```sql
CREATE TABLE IF NOT EXISTS decks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    parent_deck_id INTEGER REFERENCES decks(id),
    sort_order INTEGER NOT NULL DEFAULT 0,
    archived INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_decks_parent ON decks(parent_deck_id);
CREATE INDEX IF NOT EXISTS idx_decks_archived ON decks(archived);
```

### 3. `cards`
```sql
CREATE TABLE IF NOT EXISTS cards (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    deck_id INTEGER NOT NULL REFERENCES decks(id) ON DELETE CASCADE,
    front TEXT NOT NULL,
    back TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    -- FSRS scheduling state
    due TEXT NOT NULL DEFAULT (datetime('now')),        -- ISO8601 due timestamp
    interval REAL NOT NULL DEFAULT 0,                   -- days
    stability REAL NOT NULL DEFAULT 0,                  -- FSRS stability
    difficulty REAL NOT NULL DEFAULT 0,                 -- FSRS difficulty
    reps INTEGER NOT NULL DEFAULT 0,                    -- total reviews
    lapses INTEGER NOT NULL DEFAULT 0,                  -- failed reviews
    state INTEGER NOT NULL DEFAULT 0,                   -- 0=new, 1=learning, 2=review, 3=relearning
    step INTEGER NOT NULL DEFAULT 0,                    -- learning step index
    deleted INTEGER NOT NULL DEFAULT 0                  -- soft delete
);
CREATE INDEX IF NOT EXISTS idx_cards_deck ON cards(deck_id);
CREATE INDEX IF NOT EXISTS idx_cards_due ON cards(due);
CREATE INDEX IF NOT EXISTS idx_cards_state ON cards(state);
CREATE INDEX IF NOT EXISTS idx_cards_deck_due ON cards(deck_id, due);
```

### 4. `reviews` (review history)
```sql
CREATE TABLE IF NOT EXISTS reviews (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    card_id INTEGER NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
    rating INTEGER NOT NULL,            -- 1=Again, 2=Hard, 3=Good, 4=Easy
    reviewed_at TEXT NOT NULL DEFAULT (datetime('now')),
    interval_before REAL NOT NULL,
    interval_after REAL NOT NULL,
    stability_before REAL NOT NULL,
    stability_after REAL NOT NULL,
    difficulty_before REAL NOT NULL,
    difficulty_after REAL NOT NULL,
    due_before TEXT NOT NULL,
    due_after TEXT NOT NULL,
    review_duration_ms INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_reviews_card ON reviews(card_id);
CREATE INDEX IF NOT EXISTS idx_reviews_reviewed_at ON reviews(reviewed_at);
```

### 5. `settings`
```sql
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
-- Example rows:
-- daily_new_limit = "20"
-- daily_review_limit = "200"
-- backup_location = "C:\\Users\\...\\NerDOut\\backups"
-- auto_backup_enabled = "true"
-- theme = "light"
-- keyboard_shortcuts = JSON string
```

### 6. `backups` (backup metadata)
```sql
CREATE TABLE IF NOT EXISTS backups (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    filename TEXT NOT NULL,
    path TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    type TEXT NOT NULL,                 -- 'manual' | 'automatic'
    size_bytes INTEGER NOT NULL,
    checksum TEXT NOT NULL              -- SHA-256 of backup file
);
CREATE INDEX IF NOT EXISTS idx_backups_created_at ON backups(created_at);
```

## Migrations
Migrations are numbered SQL files applied in order. `PRAGMA user_version` tracks the applied version. Example: `001_initial.sql` creates all tables above.

## Notes
- `due` stored as ISO8601 UTC text for easy comparison and indexing.
- FSRS state lives on `cards` so scheduling persists across sessions.
- Soft delete (`deleted` flag) on cards to protect against accidental data loss; hard delete optional later.
- Review history is append-only and never modified after insert.
