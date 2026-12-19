# NerDOut — Application Architecture

## Layered Architecture (Clean Architecture)

```
┌─────────────────────────────────────────┐
│  Presentation Layer (React + shadcn/ui) │  ← src/
│  (pages, components, hooks, services)   │
├─────────────────────────────────────────┤
│  Tauri Command Layer                    │  ← src-tauri/src/commands.rs
│  (input validation, DTOs, error map)    │
├─────────────────────────────────────────┤
│  Application Services                   │  ← src-tauri/src/services/
│  (study service, deck service, etc.)    │
├─────────────────────────────────────────┤
│  Domain / Business Logic                │  ← src-tauri/src/domain/
│  (FSRS scheduling, import/export rules) │
├─────────────────────────────────────────┤
│  Data Access Layer                      │  ← src-tauri/src/db/
│  (SQLite queries, migrations, models)   │
└─────────────────────────────────────────┘
```

## Responsibilities

### Presentation Layer
- React components, TypeScript, Tailwind CSS.
- Calls Tauri commands via `invoke`.
- Local UI state only; no business logic.
- Validates user input before invoking commands.

### Tauri Command Layer
- Async Rust functions exposed to frontend via `#[tauri::command]`.
- Receives structured input (serde deserialization), returns `Result<T, AppError>`.
- Thin orchestration: delegates to Application Services.

### Application Services
- Orchestrates domain logic + data access.
- Transactions, validation of business rules (e.g., "cannot delete deck with cards unless confirmed").
- Coordinates FSRS scheduling with review persistence.

### Domain / Business Logic
- Pure FSRS scheduling calculations.
- Import/export transformation rules (CSV ↔ internal model, APKG ↔ internal model).
- No dependency on Tauri or SQLite.

### Data Access Layer
- SQLite connection management.
- Parameterized queries via `rusqlite`.
- Migration runner.
- Data models (structs with serde + FromRow).

## Error Handling
- Custom `AppError` enum: `DbError`, `ValidationError`, `NotFound`, `ImportError`, `BackupError`, `IoError`, `FsrsError`.
- Commands return `Result<T, AppError>`; Tauri serializes to frontend as `{ error: { code, message } }`.
- Frontend displays user-friendly error dialogs; never silently discards data.

## Technology Choices
| Concern | Choice | Reason |
|---------|--------|--------|
| Desktop framework | Tauri 2 | Lightweight, native Windows, Rust backend |
| Frontend | React + TypeScript + Vite | Type safety, fast dev, modern |
| Styling | Tailwind CSS | Utility-first, consistent design |
| UI components | shadcn/ui | Accessible, copyable source, no heavy runtime |
| Database | SQLite (`rusqlite`) | Serverless, single file, reliable |
| Math rendering | KaTeX | LaTeX support, offline, fast |
| FSRS | maintained Rust crate | Do not hand-roll scheduling algorithm |
| APKG | zip + SQLite parsing | Anki package format compatibility |

## Data Flow (Study Example)
1. Frontend invokes `study_get_next_card(deck_id)`.
2. Command validates deck exists, queries due cards via DB layer.
3. If card found, returns card front + scheduling info.
4. User clicks "Show Answer" → frontend reveals back locally (no command).
5. User rates card (1-4) → frontend invokes `study_record_review(card_id, rating)`.
6. Service runs FSRS calculation, updates card state, inserts review row — all in one transaction.
7. Returns updated card scheduling info.

## Frontend ↔ Backend Contract
- All commands async, return JSON-serializable results or errors.
- Dates as ISO8601 strings.
- IDs as integers.
- Ratings as integers 1-4 matching FSRS convention.
