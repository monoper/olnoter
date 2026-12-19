use axum::extract::{Path, State};
use serde::Serialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppError;
use axum::Json;

#[derive(Serialize, Debug, ToSchema)]
pub struct GetNoteResult {
    pub id: Uuid,
    pub title: String,
    pub chunks: Vec<GetNoteChunkResult>,
}

#[derive(Serialize, Debug, ToSchema)]
pub struct GetNoteChunkResult {
    pub index: i32,
    pub id: Uuid,
    pub content: String,
}

#[derive(sqlx::FromRow)]
struct NoteMetaData {
    id: Uuid,
    title: String,
}

#[utoipa::path(
    get,
    path = "/notes/{id}",
    responses((status = 200, description = "Successful response", body = GetNoteResult))
)]
pub async fn get_note(
    Path(id): Path<Uuid>,
    State(pool): State<PgPool>,
) -> Result<Json<GetNoteResult>, AppError> {
    let note_metadata = sqlx::query_as!(
        NoteMetaData,
        "SELECT id, title FROM notes
            where id = $1",
        id
    )
    .fetch_one(&pool)
    .await?;

    let note_chunks = sqlx::query_as!(
        GetNoteChunkResult,
        "SELECT id, chunk_index as index, content FROM note_chunks
            WHERE note_id = $1
            ORDER BY chunk_index",
        id
    )
    .fetch_all(&pool)
    .await?;

    let note = GetNoteResult {
        id: note_metadata.id,
        title: note_metadata.title,
        chunks: note_chunks,
    };

    Ok(Json(note))
}

#[cfg(test)]
mod tests;
