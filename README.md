# Plan

1. Documents to be ingested by API on a timer from the UI
1. DOcuments are persisted with TS vector
1. Query will watch the table for inbound document chunks without an embedding. Worker process to handle embedding generation
1. Searches done via chat will pull the embeddings and pass context to model.

# Backend

Rust API in `backend/`, built with Axum and SQLx on Postgres. It stores notes as chunks, serves note CRUD, import/export and search, and runs a background worker that generates embeddings through Ollama every 30 seconds.

```sh
cd backend
cargo run
```

The API listens on http://localhost:3000, with Swagger UI at http://localhost:3000/swagger-ui.

## Migrations

Migrations live in `backend/migrations`. Run these commands from `backend/`. They need `sqlx-cli` and `DATABASE_URL`, which the dev container already provides.

```sh
# Create a migration
sqlx migrate add <description>

# Apply pending migrations
sqlx migrate run

# Show which migrations have been applied
sqlx migrate info
```

The backend also applies pending migrations when it starts. On a new database, or when a query depends on a new migration, run `sqlx migrate run` before building: SQLx checks queries against the live database at compile time.

## Tests

Integration tests start throwaway Postgres containers, so they need a running Docker daemon. GitHub Actions runs them on pull requests and pushes to `main`.

```sh
cargo test
```

CI builds without a database, using the query cache in `backend/.sqlx`. After changing a `sqlx::query!` call or a migration, refresh the cache and commit it:

```sh
cargo sqlx prepare -- --all-targets
```

# Frontend

React and TypeScript app in `frontend/`, built with Vite. It uses TanStack Query for data fetching, Tiptap for the Markdown note editor, and Tailwind CSS for styling.

```sh
cd frontend
pnpm install
pnpm dev
```

The app runs on http://localhost:5173 and expects the backend on port 3000.

The API client in `src/api/Api.ts` is generated. After changing backend endpoints, regenerate it with the backend running:

```sh
pnpm generate-api
```
