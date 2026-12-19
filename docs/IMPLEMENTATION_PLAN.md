# NerDOut — Implementation Plan

## Project Overview
Offline-first, minimalist flashcard application for Windows using Tauri 2, React + TypeScript + Vite, Tailwind CSS, shadcn/ui, Rust backend, SQLite database, KaTeX math rendering, and FSRS spaced repetition.

## Constraints
- NO local Rust toolchain on developer machine.
- All Rust code written locally by agent; compiled/packaged entirely via GitHub Actions (Windows runner).
- Local workflow requires only Node.js and Git.

## Phases

### Phase 1 — Scaffold & Configuration
- [x] Inspect repository (empty → greenfield)
- [ ] Create project directory structure (src-tauri/, src/)
- [ ] Write Cargo.toml (Rust) and package.json (frontend)
- [ ] Write tauri.conf.json
- [ ] Write Vite, Tailwind, TypeScript configs
- [ ] Create GitHub Actions workflow (.github/workflows/build.yml)
- [ ] Create docs (this plan, database schema, architecture)

### Phase 2 — Database Layer (Rust)
- [ ] Define SQLite schema (decks, cards, reviews, settings, backups)
- [ ] Implement connection pool / single connection management
- [ ] Implement migrations system (versioned SQL files)
- [ ] Implement DAO functions for decks, cards, reviews, settings, backups
- [ ] Wrap all mutating operations in transactions

### Phase 3 — Tauri Commands (Rust)
- [ ] Deck commands: list, create, rename, delete, get, search, sort
- [ ] Card commands: create, update, delete, get, browse by deck
- [ ] Study commands: get due cards, record review (FSRS), next card
- [ ] FSRS integration: scheduling calculations
- [ ] Settings commands: get, set
- [ ] Backup commands: create, list, restore, configure location
- [ ****] Import commands: CSV, APKG
- [ ] Export commands: CSV, APKG
- [ ] Statistics commands: aggregate review data

### Phase 4 — FSRS Scheduling (Rust)
- [ ] Add FSRS crate dependency (maintained implementation)
- [ ] Implement next-interval / due-date calculation
- [ ] Store scheduling state (due date, interval, ease, stability, difficulty) in reviews/cards tables

### Phase 5 — Frontend Shell & UI (React + shadcn/ui)
- [ ] Set up shadcn/ui components (button, input, dialog, card, table, etc.)
- [ ] Persistent left sidebar navigation (Home, Decks, Statistics, Settings)
- [ ] Main content area with route-based page switching
- [ ] Light theme, restrained accent color, subtle borders

### Phase 6 — Pages
- [ ] Dashboard: welcome, date, Start Review, due/new/learning counts, activity chart, recent decks
- [ ] Decks: list with search/sort, create/rename/delete, open deck, browse cards, start study
- [ ] Card Editor: front/back text, LaTeX math with KaTeX preview
- [ ] Study Mode: distraction-free, front → Show Answer → back + Again/Hard/Good/Easy, keyboard shortcuts (Space/1/2/3/4/Esc)
- [ ] Statistics: totals, retention, streaks, daily activity chart
- [ ] Settings: daily limits, backup config, import/export prefs, app info
- [ ] Import/Export: CSV mapping, APKG import/export with unsupported-feature reporting

### Phase 7 — Import / Export
- [ ] CSV import with column mapping UI
- [ ] CSV export
- [ ] APKG import (SQLite inside zip, deck structure, cards, media handling, unsupported-feature warnings)
- [ ] APKG export (preserve decks/cards/content, media where feasible)

### Phase 8 — Backup System
- [ ] Manual backup trigger
- [ ] Automatic backup (on close / scheduled)
- [ ] Restore from backup
- [ ] Configurable backup location
- [ ] Backup status UI in Settings

### Phase 9 — Statistics
- [ ] Total cards, total reviews, cards learned
- [ ] Daily review activity chart
 ****] Review history table
 ****] Retention rate calculation
 ****] Study streak calculation

### Phase 10 — Polish & Testing
- [ ] Error handling throughout (graceful UI errors, no silent data loss)
- [ ] Input validation
- [ ] Keyboard shortcuts global registration
- [ ] Frontend type safety (no unnecessary `any`)
- [ ] Manual test flows
- [ ] Update docs

### Phase 11 — CI / Distribution
- [ ] GitHub Actions Windows build (install Node, Rust, deps, build Tauri, produce MSI/EXE installer)
- [ ] Verify artifact generation

## Decision Log
- Rust toolchain: GitHub Actions only (per user requirement).
- SQLite: `rusqlite` + `tauri-plugin-sql` for DB access.
- FSRS: maintained Rust crate (not hand-rolled).
- APKG: zip + SQLite parsing implemented in Rust (no hand-rolled algorithm for FSRS).
- Charts: lightweight SVG or charting lib kept minimal.
