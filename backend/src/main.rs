use axum::Json;
use axum::extract::{Path, Query};
use axum::extract::connect_info::ConnectInfo;
use axum::{
    Router,
    http::{ StatusCode},
    extract::{
        State,
        ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
    routing::any,
};
use ollama_rs::Ollama;
use ollama_rs::generation::embeddings::request::GenerateEmbeddingsRequest;
use serde::Deserialize;
use sha256::digest;
use sqlx::{
    postgres::{PgPool, PgPoolOptions},
};
use std::{io::Error, ops::ControlFlow};
use std::{net::SocketAddr, path::PathBuf};
use thiserror::Error;
use tokio::{
    net::TcpListener,
    time::{Duration, interval},
};
use tracing::{error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

use axum_extra::TypedHeader;

use crate::AppError::IncomingUpdateError;

#[derive(Deserialize, Debug)]
struct IncomingNoteUpdates {
    id: Uuid,
    title: String,
    content: String,
}
#[derive(Deserialize, Debug)]
struct CreateNote {
    title: String,
    content: String,
}
#[derive(Deserialize, Debug)]
struct NoteListEntry {
    id: Uuid,
    title: String,
}
#[derive(Debug, Deserialize, Default)]
pub struct Pagination {
    pub offset: Option<usize>,
    pub limit: Option<usize>,
}

async fn process_embeddings() {
    let mut ticker = interval(Duration::from_secs(60));

    let ollama = Ollama::new("http://192.168.86.133".to_string(), 11390);
    
    
let request = GenerateEmbeddingsRequest::new("qwen3-embedding:4b".to_string(), "".into());
let res = ollama.generate_embeddings(request).await.unwrap();
    
    loop {
        ticker.tick().await; // Waits for the next interval tick
        println!("Performing background cleanup...");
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


    let db_connection_str = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost".to_string());

    // set up connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_connection_str)
        .await
        .expect("can't connect to database");
    tokio::spawn(process_embeddings());

    //Needs to be updated to handle failure
    let _ = sqlx::migrate!("./migrations").run(&pool).await;

    let app = Router::new()
                        .route("/ws", any(ws_handler))
                        .with_state(pool);

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();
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
//Add endpoints here for get all documents, infinite loading list
//Add endpoint for get document initially
//Add endpoint for initial document create. This needs to be debounced by the UI
//
//Map to actual document
async fn get_document(
    Path(id): Path<Uuid>,
    State(pool): State<PgPool>) 
    -> Result<String, (StatusCode, String)>  {
    let note = sqlx::query_scalar!(
        "SELECT id FROM notes
            where id = $1",
        id
    )
    .fetch_one(&pool)
    .await;

    note
}

async fn create_document(
    Json(input): Json<CreateNote>,
    State(pool): State<PgPool>){

    let note_update = IncomingNoteUpdates{
        id: Uuid::now_v7(),
        title: input.title,
        content: input.content
    };
    //map this to a result
    persist_content(note_update, pool).await?
    
}

async fn get_documents(pagination: Query<Pagination>,
    State(pool): State<PgPool>) {

}

async fn search_documents() {

}

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Error with DB")]
    DbError(#[from] sqlx::Error),
    #[error("Incoming note failed to deserialize!")]
    IncomingUpdateError(#[from] serde_json::Error),
    #[error("Failed to parse message text into String!")]
    ParsingFailed,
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
    //This will fail for all updates as it creates a new key each time.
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

struct ContentChunks {
    idx: usize,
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
