# olnoter

A notes app with nested notes, a Markdown editor, zip import, and search that combines keywords with meaning.

## Contents

- [Tech stack](#tech-stack)
- [Getting started](#getting-started)
- [Project structure](#project-structure)
- [Tests](#tests)
- [Migrations](#migrations)
- [API client](#api-client)
- [Plan](#plan)
- [Authorship](#authorship)

## Tech stack

| Part | Built with |
|---|---|
| Backend | Rust, Axum, SQLx |
| Database | Postgres 18 with pgvector and pg_textsearch |
| Embeddings | Ollama, using `qwen3-embedding:4b` |
| Frontend | React, TypeScript, Vite, TanStack Query, Tiptap, Tailwind CSS |

## Getting started

You need Docker, an editor that supports [dev containers](https://containers.dev), and an Ollama server with the `qwen3-embedding:4b` model. The dev container provides everything else, including Postgres and `DATABASE_URL`.

1. Open the repo in the dev container.
2. Set your Ollama host and port in `backend/src/main.rs`.
3. Apply the migrations. SQLx checks queries against the database at compile time, so a new database needs this before the first build.

   ```sh
   cd backend
   sqlx migrate run
   ```

4. Start the backend:

   ```sh
   cargo run
   ```

5. In a second terminal, start the frontend:

   ```sh
   cd frontend
   pnpm install
   pnpm dev
   ```

| Service | URL |
|---|---|
| Frontend | http://localhost:5173 |
| API | http://localhost:3000 |
| Swagger UI | http://localhost:3000/swagger-ui |

## Project structure

```
.devcontainer/        Dev container and Postgres image
.github/workflows/    CI
backend/
  migrations/         Database migrations
  src/api/notes/      One file per endpoint, with its tests in a matching folder
  src/background_worker.rs   Generates embeddings every 30 seconds
  src/test_support.rs        Shared test helpers
frontend/
  src/api/Api.ts      Generated API client
  src/components/     UI components
  src/pages/          Pages
```

## Tests

### Backend

The tests start throwaway Postgres containers, so Docker must be running. They also download a tokenizer from Hugging Face the first time.

```sh
cd backend
cargo test              # all tests
cargo test get_notes    # one endpoint
```

GitHub Actions runs them on pull requests and pushes to `main`.

### Frontend

There are no frontend tests yet. To run the linter:

```sh
cd frontend
pnpm lint
```

## Migrations

Run these from `backend/`:

```sh
sqlx migrate add <description>    # create a migration in backend/migrations
sqlx migrate run                  # apply pending migrations
sqlx migrate info                 # show which migrations have been applied
```

Write the SQL before starting the backend, because it applies pending migrations on startup. Don't edit a migration once it has been applied. Add a new one instead.

CI builds without a database, using the query cache in `backend/.sqlx`. After changing a migration or a `sqlx::query!` call, refresh the cache and commit it:

```sh
cargo sqlx prepare -- --all-targets
```

## API client

`frontend/src/api/Api.ts` is generated from the backend's OpenAPI spec. After changing an endpoint, regenerate it with the backend running:

```sh
cd frontend
pnpm generate-api
```

The generator leaves `baseUrl` empty, so set it back to `http://localhost:3000` in `Api.ts` afterwards.

## Plan

1. The API ingests documents from the UI on a timer.
2. Documents are stored with a text search vector.
3. A worker watches for document chunks without an embedding and generates them.
4. Chat searches pull the embeddings and pass the context to the model.

## Authorship

See [AUTHORSHIP.md](AUTHORSHIP.md) for who wrote what and where Claude assisted.
