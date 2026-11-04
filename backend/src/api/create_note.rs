use crate::{AppError, utils::basic_text_chunk_splitter};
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
    responses((status = 200, description = "Successful response", body = CreateNote))
)]
pub async fn create_note(
    State(pool): State<PgPool>,
    Json(input): Json<CreateNote>,
) -> Result<String, AppError> {
    let new_id = Uuid::now_v7();

    let content_chunks = basic_text_chunk_splitter(&input.content, 2500);
    let mut tx = pool.begin().await?;

    let _ = sqlx::query!(
        "INSERT INTO notes (id, title)
        VALUES ($1, $2)",
        new_id,
        input.title
    )
    .execute(&mut *tx)
    .await?;
    for chunk in content_chunks.iter() {
        sqlx::query!(
            "INSERT INTO note_chunks (note_id, id, chunk_index, content, content_hash) 
                        VALUES ($1, $2, $3, $4, $5)",
            new_id,
            Uuid::now_v7(),
            chunk.idx as i32,
            chunk.chunk,
            chunk.hash
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(new_id.to_string())
}
