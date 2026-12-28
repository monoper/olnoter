use crate::{AppError, utils::chunk_content};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug)]
struct ExportNote {
    title: String,
}
#[derive(Debug)]
struct ExportNoteChunk {
    content: String,
}

#[utoipa::path(
    put,
    path = "/notes/{id}/export",
    responses((status = 204, description = "Successful response"))
)]
pub async fn export_note(
    Path(id): Path<Uuid>,
    State(pool): State<PgPool>,
) -> Result<StatusCode, AppError> {
    let note_title = sqlx::query_as!(
        ExportNote,
        "SELECT title FROM notes
            where id = $1",
        id
    )
    .fetch_one(&pool)
    .await?;

    let note_chunks = sqlx::query_as!(
        ExportNoteChunk,
        "SELECT content FROM note_chunks
            WHERE note_id = $1
            ORDER BY chunk_index",
        id
    )
    .fetch_all(&pool)
    .await?;

    let mut note_export = String::from(note_title.title);

    for note_chunk in note_chunks {
        note_export += &note_chunk.content;
    }
    //return as file download
    Ok(StatusCode::ACCEPTED)
}

#[cfg(test)]
mod tests;
