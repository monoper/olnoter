use ollama_rs::generation::embeddings::request::GenerateEmbeddingsRequest;
use pgvector::Vector;
use sqlx::PgPool;
use uuid::Uuid;

use crate::AppError;
use ollama_rs::Ollama;

use tokio::time::{Duration, interval};
use tracing::{error, info};

struct UnprocessedNote {
    id: Uuid,
    content: String,
    content_hash: String,
}

async fn process_embeddings(pool: &PgPool, ollama: &Ollama) -> Result<(), AppError> {
    let list = sqlx::query_as!(
        UnprocessedNote,
        "SELECT id, content, content_hash FROM note_chunks where embedding is null LIMIT 10"
    )
    .fetch_all(pool)
    .await?;

    for unprocessed_note in list {
        let request = GenerateEmbeddingsRequest::new(
            "qwen3-embedding:4b".to_string(),
            unprocessed_note.content.into(),
        )
        .dimensions(1536);
        let res = ollama.generate_embeddings(request).await;

        if let Err(ollama_error) = res {
            error!(
                "Could not process chunk into embedding! Chunk ID: {:?}. Error: {:?}",
                unprocessed_note.id, ollama_error
            );
            continue;
        }

        let Ok(embedding) = res else { continue };
        if let Some(embedding) = embedding.embeddings.first() {
            let v = Vector::from(embedding.clone());

            let update_result = sqlx::query!(
                "UPDATE note_chunks
                        SET embedding = $1::vector
                        WHERE id = $2
                        AND content_hash = $3",
                v as _,
                unprocessed_note.id,
                unprocessed_note.content_hash
            )
            .execute(pool)
            .await;

            if let Err(update_result_error) = update_result {
                error!(
                    "Could not update chunk with embedding! Chunk ID: {:?}. Error: {:?}",
                    unprocessed_note.id, update_result_error
                );
                continue;
            }
            info!("Processed chunk {:?} succesfully!", unprocessed_note.id);
        }
    }

    Ok(())
}

pub async fn embedding_worker(pool: PgPool, ollama: Ollama) {
    let mut ticker = interval(Duration::from_secs(30));

    loop {
        ticker.tick().await; // Waits for the next interval tick
        println!("Performing background cleanup...");

        let _ = process_embeddings(&pool, &ollama).await;
    }
}
