//! Integration tests for `GET /notes/search`. Requires a running Docker daemon.
//! Embeddings come from a fake Ollama server, so no model is needed.

use axum::{Json, Router, http::StatusCode, routing::post};
use pgvector::Vector;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;
use uuid::Uuid;

use crate::test_support::{app_with_ollama, empty_request, insert_note, send, setup_db};

/// A 1536-dimension vector pointing along one axis. Different axes are unrelated.
fn embedding(axis: usize) -> Vec<f32> {
    let mut vector = vec![0.0; 1536];
    vector[axis] = 1.0;
    vector
}

/// Starts a fake Ollama that returns `embedding(0)` for every search term.
async fn fake_ollama() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let router = Router::new().route(
        "/api/embed",
        post(|| async { Json(json!({ "embeddings": [embedding(0)] })) }),
    );
    tokio::spawn(async move { axum::serve(listener, router).await });
    url
}

async fn insert_embedded_note(pool: &PgPool, content: &str, axis: usize) {
    let note: Uuid = insert_note(pool, "Note", None, &[content]).await;
    sqlx::query("UPDATE note_chunks SET embedding = $1 WHERE note_id = $2")
        .bind(Vector::from(embedding(axis)))
        .bind(note)
        .execute(pool)
        .await
        .unwrap();
}

async fn search(pool: &PgPool, query: &str) -> Vec<String> {
    let app = app_with_ollama(pool, &fake_ollama().await);
    let request = empty_request("GET", &format!("/notes/search?{query}"));
    let (status, body) = send(app, request).await;
    assert_eq!(status, StatusCode::OK);
    let results: Vec<Value> = serde_json::from_slice(&body).unwrap();
    results
        .iter()
        .map(|r| r["content"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn ranks_best_match_first_and_applies_limit() {
    let db = setup_db().await;
    insert_embedded_note(&db.pool, "Changing a bicycle tyre", 1).await;
    insert_embedded_note(&db.pool, "Baking sourdough bread", 0).await;

    let all = search(&db.pool, "term=sourdough").await;
    assert_eq!(all[0], "Baking sourdough bread");

    let limited = search(&db.pool, "term=sourdough&limit=1").await;
    assert_eq!(limited, ["Baking sourdough bread"]);
}

#[tokio::test]
async fn finds_keyword_match_before_it_is_embedded() {
    let db = setup_db().await;
    insert_note(&db.pool, "Note", None, &["Baking sourdough bread"]).await;

    let results = search(&db.pool, "term=sourdough").await;

    assert_eq!(results, ["Baking sourdough bread"]);
}

#[tokio::test]
async fn returns_400_without_a_term() {
    let db = setup_db().await;
    let app = app_with_ollama(&db.pool, &fake_ollama().await);

    let (status, _) = send(app, empty_request("GET", "/notes/search")).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}
