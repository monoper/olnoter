use axum::Json;
use axum::extract::{Query, State};
use bigdecimal::BigDecimal;
use ollama_rs::generation::embeddings::request::GenerateEmbeddingsRequest;
use pgvector::Vector;
use serde::{Deserialize, Serialize};
use tracing::{error, info};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{AppError, AppState};

#[derive(Debug, Deserialize, Default, IntoParams)]
pub struct SearchTerms {
    pub term: String,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize, Default, ToSchema)]
pub struct SearchResult {
    pub id: Uuid,
    pub content: String,
    #[schema(value_type = String)]
    pub rrf_score: Option<BigDecimal>,
}

#[utoipa::path(
    get,
    path = "/notes/search",
    params(SearchTerms),
    responses((status = 200, description = "Successful response", body = Vec<SearchResult>))
)]
pub async fn search_notes(
    search_query: Query<SearchTerms>,
    State(app_state): State<AppState>,
) -> Result<Json<Vec<SearchResult>>, AppError> {
    let request = GenerateEmbeddingsRequest::new(
        "qwen3-embedding:4b".to_string(),
        search_query.term.clone().into(),
    )
    .dimensions(1536);
    let embedding = app_state.ollama.generate_embeddings(request).await;

    if let Some(embedding) = embedding.unwrap().embeddings.first() {
        let v = Vector::from(embedding.clone());

        info!("{:?}", v);
        let search_results = sqlx::query_as!(
        SearchResult,
        "WITH semantic_search AS (
            SELECT id, ROW_NUMBER() OVER (ORDER BY embedding <=> $2) as rank
            FROM note_chunks
            WHERE embedding IS NOT NULL
            ORDER BY embedding <=> $2
            LIMIT 50
        ),
        bm25_search AS (
            SELECT 
                id, 
                content,
                -- pg_textsearch uses <@> where smaller/more negative is a better match
                ROW_NUMBER() OVER (ORDER BY content <@> to_bm25query($1, 'idx_docs_bm25') ASC) AS rank
            FROM note_chunks
            ORDER BY content <@> to_bm25query($1, 'idx_docs_bm25') ASC
            LIMIT 50
        )
        SELECT 
            c.id,
            c.content,
            -- Reciprocal Rank Fusion (RRF) Formula (k=60 smoothing constant)
            COALESCE(1.0 / (60.0 + s.rank), 0.0) + COALESCE(1.0 / (60.0 + k.rank), 0.0) AS rrf_score
        FROM note_chunks c
        LEFT JOIN semantic_search s ON c.id = s.id
        LEFT JOIN bm25_search k ON c.id = k.id
        WHERE s.id IS NOT NULL OR k.id IS NOT NULL
        ORDER BY rrf_score DESC
        LIMIT $3;",
        search_query.term,
        v as _,
        search_query.limit
    )
    .fetch_all(&app_state.db_pool)
    .await;

        match search_results {
            Ok(r) => {
                return Ok(Json(r));
            }
            Err(e) => {
                error!("{:?}", e);
                return Ok(Json(Vec::new()));
            }
        }
    }
    Ok(Json(Vec::new()))
}

#[cfg(test)]
mod tests;
