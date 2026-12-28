use crate::{AppError, utils::chunk_content};
use axum::Json;
use axum::extract::State;
use serde::Deserialize;
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Deserialize, Debug, ToSchema)]
pub struct CreateNote {
    pub title: String,
    pub content: String,
}

#[utoipa::path(
    post,
    path = "/notes",
    responses((status = 200, description = "Successful response", body = String))
)]
pub async fn create_note(
    State(pool): State<PgPool>,
    Json(input): Json<CreateNote>,
) -> Result<String, AppError> {
    let new_id = Uuid::now_v7();

    let content_chunks = chunk_content(&input.content, 2500)?;
    let mut tx = pool.begin().await?;

    let _ = sqlx::query!(
        "INSERT INTO notes (id, title)
        VALUES ($1, $2)",
        new_id,
        input.title
    )
    .execute(&mut *tx)
    .await?;

    let mut ids = Vec::with_capacity(content_chunks.len());
    let mut chunk_index: Vec<i16> = Vec::with_capacity(content_chunks.len());
    let mut content = Vec::with_capacity(content_chunks.len());
    let mut content_hash = Vec::with_capacity(content_chunks.len());

    for chunk in content_chunks {
        ids.push(chunk.id);
        chunk_index.push(chunk.idx as i16);
        content.push(chunk.chunk);
        content_hash.push(chunk.hash);
    }
    sqlx::query(
        "INSERT INTO note_chunks (id, note_id, chunk_index, content, content_hash)
            SELECT u.id, $2, u.idx, u.content, u.hash
            FROM UNNEST($1::uuid[], $3::int[], $4::text[], $5::text[]) AS u(id, idx, content, hash);
            ",
    )
    .bind(&ids)
    .bind(new_id)
    .bind(&chunk_index)
    .bind(&content)
    .bind(&content_hash)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(new_id.to_string())
}

#[cfg(test)]
mod tests;
