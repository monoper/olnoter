# Authorship

Will Harper owns all work in this repo. Claude (Claude Code) is a tool that assisted with parts of it.

This file records where Claude assisted, for attribution at release and long-term tracking. Paths ending in `/` cover everything inside.

- **Claude**: written by Claude at Will's request.
- **Will, from Claude's suggestion**: Claude proposed the change in chat and Will added it to the code.
- **Will**: not written by Claude in a recorded session.
- **Unconfirmed**: written before the session that created this file, with no record of whether Claude helped.

## Up to `6735037`

Will. `backend/src/api/notes/get_note/tests.rs` is unconfirmed.

## After `6735037`

| Path | Part | Author |
|---|---|---|
| `backend/src/test_support.rs` | `TestDb`, `setup_db` | Moved by Claude from `get_note/tests.rs` (unconfirmed) |
| `backend/src/test_support.rs` | Everything else | Claude |
| `backend/src/api/notes/*/tests.rs` | All except `get_note/tests.rs` | Claude |
| `backend/src/api/notes/*.rs`, `backend/src/main.rs` | `#[cfg(test)]` module declarations | Claude, except in `get_note.rs` |
| `backend/src/api/notes/get_notes.rs` | Recursive query and tree building | Will |
| `backend/src/api/notes/get_notes.rs` | Root pagination, default and maximum limit, `params(Pagination)` | Will, from Claude's suggestion |
| `backend/src/api/notes/get_notes.rs` | Final `ORDER BY id` | Claude |
| `backend/src/utils.rs` | `IntoParams`, `.with_trim(false)` | Will, from Claude's suggestion |
| `backend/src/api/notes/search_notes.rs` | `WHERE embedding IS NOT NULL` | Will, from Claude's suggestion |
| `backend/src/api/notes/create_child_note.rs`, `backend/src/api/notes.rs` | Child note endpoint and route | Will |
| `backend/migrations/20261219111155_create_directories.sql` | All | Will |
| `backend/Cargo.toml`, `backend/Cargo.lock` | `backtrace-on-stack-overflow` | Will |
| `frontend/src/components/`, `frontend/src/pages/` | All changes | Will |
| `.github/workflows/backend-tests.yml` | All | Claude |
| `.devcontainer/postgres.Dockerfile` | amd64 support | Claude |
| `.devcontainer/devcontainer.json` | Docker-in-Docker | Claude |
| `README.md` | "Tests" section | Claude |
| `README.md` | Other changes | Unconfirmed |
| `.claude/` | Hooks, settings and skill | Unconfirmed |

## Generated files

Tool output, not written by hand:

- `frontend/src/api/Api.ts`: `pnpm generate-api`
- `backend/.sqlx/`: `cargo sqlx prepare`

## Keeping this up to date

Update this file in the same commit as the change it describes. Record Claude's assistance here only, never as a co-author in commit messages.
