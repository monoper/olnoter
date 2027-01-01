# Authorship

monoper owns all work in this repo. Claude (Claude Code) is a tool that assisted with parts of it.

This file records where Claude assisted, for attribution at release and long-term tracking. Paths ending in `/` cover everything inside.

- **Claude**: written by Claude at monoper's request.
- **monoper, from Claude's suggestion**: Claude proposed the change in chat and monoper added it to the code.
- **monoper**: not written by Claude in a recorded session.
- **Unconfirmed**: written before the session that created this file, with no record of whether Claude helped.

## Up to `6735037`

Everything is by monoper, including the original version of these endpoints in `backend/src/api/notes/`. The one exception is `get_note/tests.rs`, which is unconfirmed.

| File | Endpoint | Author |
|---|---|---|
| `create_note.rs` | `POST /notes` | monoper |
| `get_note.rs` | `GET /notes/{id}` | monoper |
| `get_notes.rs` | `GET /notes` | monoper |
| `search_notes.rs` | `GET /notes/search` | monoper |
| `update_note.rs` | `PUT /notes/{id}` | monoper |
| `delete_note.rs` | `DELETE /notes/{id}` | monoper |
| `bulk_import_notes.rs` | `POST /notes/import` | monoper |
| `export_note.rs` | `PUT /notes/{id}/export` | monoper |

The child note endpoint and later changes to these files are listed below.

## After `6735037`

| Path | Part | Author |
|---|---|---|
| `backend/src/test_support.rs` | `TestDb`, `setup_db` | Moved by Claude from `get_note/tests.rs` (unconfirmed) |
| `backend/src/test_support.rs` | Everything else | Claude |
| `backend/src/api/notes/*/tests.rs` | All except `get_note/tests.rs` | Claude |
| `backend/src/api/notes/*.rs`, `backend/src/main.rs` | `#[cfg(test)]` module declarations | Claude, except in `get_note.rs` |
| `backend/src/api/notes/get_notes.rs` | Recursive query and tree building | monoper |
| `backend/src/api/notes/get_notes.rs` | Root pagination, default and maximum limit, `params(Pagination)` | monoper, from Claude's suggestion |
| `backend/src/api/notes/get_notes.rs` | Final `ORDER BY id` | Claude |
| `backend/src/utils.rs` | `IntoParams`, `.with_trim(false)` | monoper, from Claude's suggestion |
| `backend/src/api/notes/search_notes.rs` | `WHERE embedding IS NOT NULL` | monoper, from Claude's suggestion |
| `backend/src/api/notes/create_child_note.rs`, `backend/src/api/notes.rs` | Child note endpoint and route | monoper |
| `backend/migrations/20261219111155_create_directories.sql` | All | monoper |
| `backend/Cargo.toml`, `backend/Cargo.lock` | `backtrace-on-stack-overflow` | monoper |
| `frontend/src/components/`, `frontend/src/pages/` | All changes, except those below | monoper |
| `frontend/src/components/generic-error.tsx` | Styled error page | Claude |
| `frontend/src/components/file-dropzone.tsx` | All | Claude |
| `frontend/src/pages/bulk-upload.tsx` | All except the original attachment markup | Claude |
| `frontend/src/lib/note-drafts.ts` | All | Claude |
| `frontend/src/pages/note-page.tsx` | `GenericError` props and retry, updating the cache on save, syncing between tabs, draft recovery | Claude |
| `frontend/src/pages/note-page.tsx` | Title regex, saving on page hide, `keepalive` | monoper, from Claude's suggestion |
| `.github/workflows/backend-tests.yml` | All | Claude |
| `.devcontainer/postgres.Dockerfile` | amd64 support | Claude |
| `.devcontainer/devcontainer.json` | Docker-in-Docker | Claude |
| `README.md` | Current layout and "Tests" section | Claude |
| `README.md` | Plan | monoper |
| `README.md` | Original backend, frontend and migration notes | Unconfirmed |
| `.claude/` | Hooks, settings and skill | Unconfirmed |

## Generated files

Tool output, not written by hand:

- `frontend/src/api/Api.ts`: `pnpm generate-api`
- `backend/.sqlx/`: `cargo sqlx prepare`

## Keeping this up to date

Update this file in the same commit as the change it describes. Record Claude's assistance here only, never as a co-author in commit messages.
