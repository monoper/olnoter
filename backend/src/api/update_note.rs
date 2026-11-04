use crate::{AppError, utils::basic_text_chunk_splitter};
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
    responses((status = 200, description = "Successful response", body = UpdateNote))
)]
pub async fn update_note(
    Path(id): Path<Uuid>,
    State(pool): State<PgPool>,
    Json(input): Json<UpdateNote>,
) -> Result<StatusCode, AppError> {
    let content_chunks = basic_text_chunk_splitter(&input.content, 2500);
    let mut tx = pool.begin().await?;

    let _ = sqlx::query!(
        "UPDATE notes
        SET title = $2
        WHERE id = $1
        AND title <> $2",
        id,
        input.title
    )
    .execute(&mut *tx)
    .await?;

    if !content_chunks.is_empty() {
        sqlx::query!(
            "CREATE TEMPORARY TABLE note_chunk_incoming (
                id UUID,
                note_id UUID,
                chunk_index INT,
                content TEXT,
                content_hash VARCHAR(64)) 
                ON COMMIT DROP;",
        )
        .execute(&mut *tx)
        .await?;

        let mut ids = Vec::with_capacity(content_chunks.len());
        let mut note_id = Vec::with_capacity(content_chunks.len());
        let mut chunk_index: Vec<i16> = Vec::with_capacity(content_chunks.len());
        let mut content = Vec::with_capacity(content_chunks.len());
        let mut content_hash = Vec::with_capacity(content_chunks.len());

        for chunk in content_chunks {
            ids.push(chunk.id);
            note_id.push(id);
            chunk_index.push(chunk.idx as i16);
            content.push(chunk.chunk);
            content_hash.push(chunk.hash);
        }

        sqlx::query(
            "INSERT INTO note_chunk_incoming (
                id,
                chunk_index,
                content,
                content_hash) SELECT * FROM UNNEST($1::uuid[], $2::int[], $3::text[], $4::text[]);

                DELETE from note_chunks
                WHERE note_id = $5
                AND id not in (SELECT ID FROM #note_chunk_incoming);
                
                UPDATE note_chunks
                SET note_chunks.content = note_chunk_incoming.content
                FROM note_chunk_incoming
                WHERE note_chunk_incoming.id = note_chunks.id
                AND note_chunk_incoming.content_hash <> note_chunks.hash
            ",
        )
        .bind(&ids)
        .bind(&chunk_index)
        .bind(&content)
        .bind(&content_hash)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(StatusCode::ACCEPTED)
}
