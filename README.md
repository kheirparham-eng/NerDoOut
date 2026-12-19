# NerDOut

Offline-first, minimalist flashcard application for Windows.

Built with:
- **Tauri 2** — desktop framework
- **React + TypeScript + Vite** — frontend
- **Tailwind CSS + shadcn/ui** — styling & components
- **Rust** — backend
- **SQLite** — local database
- **KaTeX** — mathematical notation
- **FSRS** — spaced repetition scheduling

## Principles

- Completely free, no ads, no subscriptions, no accounts.
- No internet required; all data stored locally.
- Fast, lightweight, reliable.

## Development

### Prerequisites (local machine)

Only **Node.js** and **Git** are needed locally. Rust is **not** installed locally —
compilation and packaging happen entirely in GitHub Actions on a Windows runner.

```bash
# Install dependencies
npm install

# Run the dev server (frontend only)
npm run dev
```

The dev server runs on `http://localhost:5173`. The full Tauri desktop app is built
and packaged via GitHub Actions (see `.github/workflows/build.yml`).

### Project structure

```
src/              # React frontend (pages, components, lib, types)
src-tauri/        # Rust backend (commands, services, db, domain, error)
docs/             # Implementation plan, database schema, architecture
```

## Build & release

Pushing to `main` triggers the GitHub Actions Windows build, which:
1. Installs Node.js and Rust on a Windows runner.
2. Installs frontend dependencies.
3. Builds the Tauri application.
4. Produces a Windows `.msi` installer.
5. Uploads it as a workflow artifact.

## Database

SQLite lives at `%APPDATA%\NerDOut\nerdout.db`. Migrations run on startup and are
versioned via `PRAGMA user_version`.

## License

MIT
