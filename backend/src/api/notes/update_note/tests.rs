//! Integration tests for `PUT /notes/{id}`. Requires a running Docker daemon.

use axum::http::StatusCode;
use pgvector::Vector;
use serde_json::json;
use uuid::Uuid;

use crate::test_support::{
    app, chunk_contents, find_note, insert_note, json_request, send, setup_db,
};

#[tokio::test]
async fn replaces_title_and_content() {
    let db = setup_db().await;
    let note = insert_note(&db.pool, "Old", None, &["old 1", "old 2", "old 3"]).await;
    sqlx::query("UPDATE note_chunks SET embedding = $1 WHERE note_id = $2")
        .bind(Vector::from(vec![1.0; 1536]))
        .bind(note)
        .execute(&db.pool)
        .await
        .unwrap();
    let input = json!({ "title": "New", "content": "new content" });

    let request = json_request("PUT", &format!("/notes/{note}"), input);
    let (status, _) = send(app(&db.pool), request).await;

    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(
        find_note(&db.pool, note).await,
        Some(("New".to_string(), None))
    );
    // The new content fits in one chunk, so the leftover old chunks must be gone.
    assert_eq!(chunk_contents(&db.pool, note).await, ["new content"]);

    // Changed content needs a new embedding, so the old one must be cleared.
    let embedded: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM note_chunks WHERE note_id = $1 AND embedding IS NOT NULL",
    )
    .bind(note)
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert_eq!(embedded, 0);
}

#[tokio::test]
async fn returns_404_for_unknown_note() {
    let db = setup_db().await;
    let input = json!({ "title": "New", "content": "new content" });

    let request = json_request("PUT", &format!("/notes/{}", Uuid::now_v7()), input);
    let (status, _) = send(app(&db.pool), request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}
