use axum::Json;
use axum::extract::connect_info::ConnectInfo;
use axum::extract::{FromRef, Path, Query};
use axum::http::{HeaderValue, Method};
use axum::routing::{get, post};
use axum::{
    Router,
    extract::{
        State,
        ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::any,
};
use axum_extra::TypedHeader;
use ollama_rs::Ollama;
use ollama_rs::error::OllamaError;
use ollama_rs::generation::embeddings::request::GenerateEmbeddingsRequest;
use pgvector::Vector;
use serde::{Deserialize, Serialize};
use sha256::digest;
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::types::BigDecimal;
use std::{io::Error, ops::ControlFlow};
use std::{net::SocketAddr, path::PathBuf};
use thiserror::Error;
use tokio::{
    net::TcpListener,
    time::{Duration, interval},
};
use tower_http::cors::CorsLayer;
use tracing::{error, info};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::{IntoParams, OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;
use uuid::Uuid;

use crate::AppError::IncomingUpdateError;

#[derive(Deserialize, Debug)]
struct IncomingNoteUpdates {
    id: Uuid,
    title: String,
    content: String,
}
#[derive(Deserialize, Debug, ToSchema)]
struct CreateNote {
    title: String,
    content: String,
}
#[derive(Deserialize, Debug, ToSchema)]
struct UpdateNote {
    title: String,
    content: String,
}
#[derive(Serialize, Deserialize, Debug, ToSchema)]
struct NoteListEntry {
    id: Uuid,
    title: String,
}
#[derive(Serialize, Debug)]
struct Note {
    id: Uuid,
    title: String,
    chunks: Vec<ContentChunks>,
}
#[derive(Debug, Deserialize, Default)]
pub struct Pagination {
    pub limit: Option<usize>,
    pub last_id: Option<Uuid>,
}

#[derive(sqlx::FromRow)]
struct NoteMetaData {
    id: Uuid,
    title: String,
}
#[derive(Serialize, Debug, ToSchema)]
struct GetNoteResult {
    id: Uuid,
    title: String,
    chunks: Vec<GetNoteChunkResult>,
}

#[derive(Serialize, Debug, ToSchema)]
struct GetNoteChunkResult {
    index: i32,
    id: Uuid,
    content: String,
}

struct UnprocessedNote {
    id: Uuid,
    content: String,
}

#[derive(Clone)]
struct AppState {
    db_pool: PgPool,
    ollama: Ollama,
}

impl FromRef<AppState> for PgPool {
    fn from_ref(app_state: &AppState) -> Self {
        app_state.db_pool.clone()
    }
}

#[derive(OpenApi)]
#[openapi(paths(get_document, create_document, get_documents, search_documents))]
struct ApiDoc;

async fn process_embeddings(pool: &PgPool, ollama: &Ollama) -> Result<(), AppError> {
    let list = sqlx::query_as!(
            UnprocessedNote,
            "SELECT id, content FROM note_chunks where embedding is null FOR UPDATE SKIP LOCKED LIMIT 10"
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
                        WHERE id = $2",
                v as _,
                unprocessed_note.id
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

async fn background_worker(pool: PgPool, ollama: Ollama) {
    let mut ticker = interval(Duration::from_secs(30));

    loop {
        ticker.tick().await; // Waits for the next interval tick
        println!("Performing background cleanup...");

        let _ = process_embeddings(&pool, &ollama).await;
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cors = CorsLayer::new()
        .allow_origin("http://localhost:5173".parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(tower_http::cors::Any);

    let db_connection_str = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost".to_string());

    // set up connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_connection_str)
        .await
        .expect("can't connect to database");

    let ollama = Ollama::new("http://192.168.86.133".to_string(), 11390);

    let background_pool = pool.clone();
    tokio::spawn(background_worker(background_pool, ollama.clone()));

    let app_state = AppState {
        db_pool: pool.clone(),
        ollama: ollama,
    };

    //Needs to be updated to handle failure
    let _ = sqlx::migrate!("./migrations").run(&pool).await;

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/ws", any(ws_handler))
        .route("/notes/{id}", get(get_document))
        .route("/notes", get(get_documents))
        .route("/notes", post(create_document))
        .route("/notes/search", get(search_documents))
        .with_state(app_state)
        .layer(cors);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    user_agent: Option<TypedHeader<headers::UserAgent>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    State(pool): State<PgPool>,
) -> impl IntoResponse {
    // finalize the upgrade process by returning upgrade callback.
    // we can customize the callback by sending additional info such as address.
    ws.on_upgrade(move |socket| handle_socket(socket, addr, pool))
}

async fn handle_socket(mut socket: WebSocket, who: SocketAddr, pool: PgPool) {
    if let Some(msg) = socket.recv().await {
        if let Ok(msg) = msg
            && let Ok(new_note) = parse_incoming_message(msg)
        {
            let res = persist_content(new_note, pool).await;

            if let Err(err) = res {
                error!("Error: {:?}", err);
                return;
            }
        } else {
            return;
        }
    }
}

#[derive(Debug, Deserialize, Default, IntoParams)]
struct SearchTerms {
    term: String,
    limit: Option<i64>,
}

#[derive(Debug, Serialize, Default, ToSchema)]
struct SearchResult {
    id: Uuid,
    content: String,
    #[schema(value_type = String)]
    rrf_score: Option<BigDecimal>,
}

#[utoipa::path(
    get,
    path = "/notes/search",
    params(SearchTerms),
    responses((status = 200, description = "Successful response", body = Vec<SearchResult>))
)]
async fn search_documents(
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

//Map to actual document
#[utoipa::path(
    get,
    path = "/notes/{id}",
    responses((status = 200, description = "Successful response", body = GetNoteResult))
)]
async fn get_document(
    Path(id): Path<Uuid>,
    State(pool): State<PgPool>,
) -> Result<Json<GetNoteResult>, AppError> {
    let note_metadata = sqlx::query_as!(
        NoteMetaData,
        "SELECT id, title FROM notes
            where id = $1",
        id
    )
    .fetch_one(&pool)
    .await?;

    let note_chunks = sqlx::query_as!(
        GetNoteChunkResult,
        "SELECT id, chunk_index as index, content FROM note_chunks
            where note_id = $1",
        id
    )
    .fetch_all(&pool)
    .await?;

    let note = GetNoteResult {
        id: note_metadata.id,
        title: note_metadata.title,
        chunks: note_chunks,
    };

    Ok(Json(note))
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::DbError(msg) => (StatusCode::NOT_FOUND, msg),
            IncomingUpdateError(error) => todo!(),
            AppError::ParsingFailed => todo!(),
            AppError::OllamaEmbeddingGenerationError(error) => todo!(),
        };
        (status, "".to_string()).into_response()
    }
}
#[utoipa::path(
    post,
    path = "/notes",
    responses((status = 200, description = "Successful response", body = CreateNote))
)]
async fn create_document(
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
#[utoipa::path(
    put,
    path = "/notes/{id}",
    responses((status = 200, description = "Successful response", body = UpdateNote))
)]
async fn update_document(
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

#[utoipa::path(
    get,
    path = "/notes",
    responses((status = 200, description = "Successful response", body = Vec<NoteListEntry>))
)]
async fn get_documents(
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

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Error with DB")]
    DbError(#[from] sqlx::Error),
    #[error("Incoming note failed to deserialize!")]
    IncomingUpdateError(#[from] serde_json::Error),
    #[error("Failed to parse message text into String!")]
    ParsingFailed,
    #[error("Failed to process content into embedding")]
    OllamaEmbeddingGenerationError(#[from] OllamaError),
}

async fn persist_content(note: IncomingNoteUpdates, pool: PgPool) -> Result<(), AppError> {
    let content_chunks = basic_text_chunk_splitter(&note.content, 2500);
    let mut tx = pool.begin().await?;

    //Problem: These queries need to be upserts or delete and then reinsert for the latter chunks.

    let id = sqlx::query_scalar!(
        "INSERT INTO notes (title)
        VALUES ($1)
            ON CONFLICT (id)
            DO UPDATE SET
                title = EXCLUDED.title
        RETURNING id",
        &note.title
    )
    .fetch_one(&mut *tx)
    .await?;

    for chunk in content_chunks.iter() {
        sqlx::query!(
            "INSERT INTO note_chunks (note_id, id, chunk_index, content, content_hash) 
                        VALUES ($1, $2, $3, $4, $5)
                        ON CONFLICT (chunk_index, content_hash)
                        DO UPDATE SET
                            content = EXCLUDED.content,
                            content_hash = EXCLUDED.content_hash,
                            embedding = null",
            id,
            Uuid::now_v7(),
            chunk.idx as i32,
            chunk.chunk,
            chunk.hash
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(())
}

fn parse_incoming_message(msg: Message) -> Result<IncomingNoteUpdates, AppError> {
    if let Ok(text) = msg.into_text() {
        return Ok(serde_json::from_str::<IncomingNoteUpdates>(&text)?);
    } else {
        return Err(AppError::ParsingFailed);
    }
}
#[derive(Serialize, Debug)]
struct ContentChunks {
    idx: usize,
    id: Uuid,
    chunk: String,
    hash: String,
}

fn basic_text_chunk_splitter(content: &str, chunk_length: usize) -> Vec<ContentChunks> {
    let mut chunks: Vec<ContentChunks> = Vec::new();

    let length: usize = content.len();
    let mut curr_pos: usize = 0;
    let mut end: usize = if chunk_length > length {
        length
    } else {
        chunk_length
    };

    let mut idx = 0;

    while curr_pos < length {
        let chunk = content[curr_pos..end].to_string();
        let hash = digest(&chunk);

        chunks.push(ContentChunks {
            idx: idx,
            id: Uuid::now_v7(),
            chunk: chunk,
            hash: hash,
        });
        curr_pos = end;
        end = if length - curr_pos > chunk_length {
            end + chunk_length
        } else {
            end + (length - curr_pos)
        };
        idx += 1;
    }

    chunks
}

#[cfg(test)]
mod tests {
    use super::*;
    /*
    #[test]
    fn basic_text_chunk_splitter_small_text() {
        let expected: Vec<String> = vec!["I am a tes".to_string(), "t Value".to_string()];
        let content = "I am a test Value";

        let result = basic_text_chunk_splitter(content, 10);
        assert_eq!(result, expected);
    }
    #[test]
    fn basic_text_chunk_splitter_single_chunk_text() {
        let expected: Vec<String> = vec!["I am a test Value".to_string()];
        let content = "I am a test Value";

        let result = basic_text_chunk_splitter(content, 100);
        assert_eq!(result, expected);
    }
    */
}
