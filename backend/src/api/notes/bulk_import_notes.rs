use std::io::{Cursor, Read};

use crate::utils::ContentChunks;
use crate::{AppError, utils::chunk_content};
use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use sqlx::PgPool;
use uuid::Uuid;
use zip::ZipArchive;

#[derive(Debug)]
struct ImportedNote {
    title: String,
    id: Uuid,
}

#[utoipa::path(
    post,
    path = "/notes/import",
    responses((status = 204, description = "Successful response"))
)]
#[axum::debug_handler]
pub async fn bulk_import_notes(
    State(pool): State<PgPool>,
    mut multipart: Multipart,
) -> Result<StatusCode, AppError> {
    while let Some(field) = multipart.next_field().await? {
        let data = field.bytes().await?;
        let reader = Cursor::new(data);

        let mut archive = ZipArchive::new(reader)?;

        for i in 0..archive.len() {
            let new_id = Uuid::now_v7();
            let (note_title, is_dir, contents) = {
                let mut file = archive.by_index(i)?;
                let title = file.name().to_string();
                let is_dir = file.is_dir();
                let mut contents = String::new();
                if !is_dir {
                    file.read_to_string(&mut contents)?;
                }
                (title, is_dir, contents)
            };
            if is_dir {
                insert_note_as_directory(
                    &pool,
                    ImportedNote {
                        title: note_title,
                        id: new_id,
                    },
                )
                .await?;
            } else {
                let chunks = chunk_content(&contents, 2500)?;
                insert_note(
                    &pool,
                    ImportedNote {
                        title: note_title,
                        id: new_id,
                    },
                    &chunks,
                )
                .await?;
            }
        }
    }

    Ok(StatusCode::ACCEPTED)
}

async fn insert_note_as_directory<'a>(pool: &PgPool, note: ImportedNote) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let _ = sqlx::query!(
        "INSERT INTO notes (id, title)
        VALUES ($1, $2)",
        note.id,
        note.title
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(())
}

async fn insert_note<'a>(
    pool: &PgPool,
    note: ImportedNote,
    content_chunks: &Vec<ContentChunks<'a>>,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let mut ids = Vec::with_capacity(content_chunks.len());
    let mut chunk_index: Vec<i16> = Vec::with_capacity(content_chunks.len());
    let mut content = Vec::with_capacity(content_chunks.len());
    let mut content_hash = Vec::with_capacity(content_chunks.len());

    let content_chunks_length = content_chunks.len() as i32;

    let _ = sqlx::query!(
        "INSERT INTO notes (id, title)
        VALUES ($1, $2)",
        note.id,
        note.title
    )
    .execute(&mut *tx)
    .await?;
    for chunk in content_chunks {
        ids.push(chunk.id);
        chunk_index.push(chunk.idx as i16);
        content.push(chunk.chunk.to_string());
        content_hash.push(chunk.hash.clone());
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
    .bind(note.id)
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
        note.id,
        content_chunks_length
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(())
}

#[cfg(test)]
mod tests;
