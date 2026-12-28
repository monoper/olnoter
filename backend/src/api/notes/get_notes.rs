use std::collections::HashMap;

use crate::AppError;
use crate::utils::Pagination;
use axum::Json;
use axum::extract::{Query, State};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug)]
pub struct NoteListEntryRaw {
    pub id: Uuid,
    pub title: String,
    pub parent_note_id: Option<Uuid>,
}
#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct NoteListEntry {
    pub id: Uuid,
    pub title: String,
    #[schema(no_recursion)]
    pub child_notes: Vec<NoteListEntry>,
}

#[utoipa::path(
    get,
    path = "/notes",
    params(Pagination),
    responses((status = 200, description = "Successful response", body = Vec<NoteListEntry>))
)]
pub async fn get_notes(
    pagination: Query<Pagination>,
    State(pool): State<PgPool>,
) -> Result<Json<Vec<NoteListEntry>>, AppError> {
    let limit: Option<i64> = pagination.limit.and_then(|x| x.try_into().ok());

    let list = sqlx::query_as!(
        NoteListEntryRaw,
        r#"
        WITH RECURSIVE tree AS (
            -- Anchor: root nodes
            (
                SELECT id, title, parent_note_id
                FROM notes
                WHERE parent_note_id IS NULL
                AND (id > $1 OR $1 IS NULL)
                ORDER BY id
                LIMIT $2
            )
            
            UNION ALL
            
            -- Recursive step: children
            SELECT n.id, n.title, n.parent_note_id
            FROM notes n
            INNER JOIN tree t ON n.parent_note_id = t.id
        )
        SELECT id  AS "id!", title AS "title!", parent_note_id FROM tree
        ORDER BY id
        "#,
        pagination.last_id,
        Some(limit.unwrap_or(50).clamp(1, 100))
    )
    .fetch_all(&pool)
    .await?;

    let mut map: HashMap<Option<Uuid>, Vec<NoteListEntryRaw>> = HashMap::new();

    for entry in list {
        map.entry(entry.parent_note_id).or_default().push(entry);
    }

    fn attach_nodes(
        parent_node_id: Option<Uuid>,
        map: &mut HashMap<Option<Uuid>, Vec<NoteListEntryRaw>>,
    ) -> Vec<NoteListEntry> {
        let Some(nodes) = map.remove(&parent_node_id) else {
            return Vec::new();
        };

        nodes
            .into_iter()
            .map(|node| {
                let children = attach_nodes(Some(node.id), map);
                NoteListEntry {
                    id: node.id,
                    title: node.title,
                    child_notes: children,
                }
            })
            .collect()
    }

    Ok(Json(attach_nodes(None, &mut map)))
}

#[cfg(test)]
mod tests;
