use crate::AppError;
use crate::utils::Pagination;
use axum::Json;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct NoteListEntry {
    pub id: Uuid,
    pub title: String,
}
#[utoipa::path(
    get,
    path = "/notes",
    responses((status = 200, description = "Successful response", body = Vec<NoteListEntry>))
)]
pub async fn get_notes(
    pagination: Query<Pagination>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<NoteListEntry>>, AppError> {
    let limit: Option<i64> = pagination.limit.and_then(|x| x.try_into().ok());

    let list = sqlx::query_as!(
        NoteListEntry,
        "
            select id, title from notes
             WHERE (id > $1 OR $1 IS NULL)
            ORDER BY id ASC
            LIMIT $2",
        pagination.last_id,
        limit
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(list))
}
