use crate::{AppError, utils::chunk_content};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Deserialize, Debug, ToSchema)]
pub struct UpdateNote {
    pub title: String,
    pub content: String,
}

#[utoipa::path(
    put,
    path = "/notes/{id}",
    responses((status = 204, description = "Successful response"))
)]
pub async fn update_note(
    Path(id): Path<Uuid>,
    State(pool): State<PgPool>,
    Json(input): Json<UpdateNote>,
) -> Result<StatusCode, AppError> {
    let content_chunks = chunk_content(&input.content, 2500)?;
    let mut tx = pool.begin().await?;

    let rows_affected = sqlx::query!(
        "UPDATE notes
        SET title = $2
        WHERE id = $1",
        id,
        input.title
    )
    .execute(&mut *tx)
    .await?;

    if rows_affected.rows_affected() == 0 {
        return Ok(StatusCode::NOT_FOUND);
    }

    let mut ids = Vec::with_capacity(content_chunks.len());
    let mut chunk_index: Vec<i16> = Vec::with_capacity(content_chunks.len());
    let mut content = Vec::with_capacity(content_chunks.len());
    let mut content_hash = Vec::with_capacity(content_chunks.len());

    let content_chunks_length = content_chunks.len() as i32;

    for chunk in content_chunks {
        ids.push(chunk.id);
        chunk_index.push(chunk.idx as i16);
        content.push(chunk.chunk);
        content_hash.push(chunk.hash);
    }
    sqlx::query(
        "INSERT INTO note_chunks (id, note_id, chunk_index, content, content_hash)
            SELECT u.id, $2, u.idx, u.content, u.hash
            FROM UNNEST($1::uuid[], $3::int[], $4::text[], $5::text[]) AS u(id, idx, content, hash)
            ON CONFLICT (note_id, chunk_index) DO UPDATE
            SET content = EXCLUDED.content, content_hash = EXCLUDED.content_hash, embedding = NULL
            WHERE note_chunks.content_hash <> EXCLUDED.content_hash;
            ",
    )
    .bind(&ids)
    .bind(id)
    .bind(&chunk_index)
    .bind(&content)
    .bind(&content_hash)
    .execute(&mut *tx)
    .await?;

    sqlx::query!(
        "
            DELETE from note_chunks
            WHERE note_id = $1
            AND chunk_index >= $2;
        ",
        id,
        content_chunks_length
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(StatusCode::ACCEPTED)
}

#[cfg(test)]
mod tests;
