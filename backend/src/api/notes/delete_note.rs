use axum::{
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::AppError;

#[utoipa::path(
    delete,
    path = "/notes/{id}",
    responses((status = 204, description = "Successful response"), (status = 404, description = "Note not found"))
)]
pub async fn delete_note(
    Path(id): Path<Uuid>,
    State(pool): State<PgPool>,
) -> Result<StatusCode, AppError> {
    let mut tx = pool.begin().await?;

    let rows_affected = sqlx::query!(
        "
        DELETE FROM notes where id = $1",
        id
    )
    .execute(&mut *tx)
    .await?;

    if rows_affected.rows_affected() == 0 {
        return Ok(StatusCode::NOT_FOUND);
    }

    sqlx::query!(
        "
        DELETE FROM note_chunks where note_id = $1",
        id
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(StatusCode::ACCEPTED)
}

#[cfg(test)]
mod tests;
