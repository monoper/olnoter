//! Integration tests for `POST /notes/{id}`. Requires a running Docker daemon.

use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

use crate::test_support::{
    app, chunk_contents, find_note, insert_note, json_request, send, setup_db,
};

#[tokio::test]
async fn creates_note_under_parent() {
    let db = setup_db().await;
    let parent = insert_note(&db.pool, "Parent", None, &[]).await;
    let input = json!({ "title": "Child", "content": "Child content" });

    let request = json_request("POST", &format!("/notes/{parent}"), input);
    let (status, body) = send(app(&db.pool), request).await;

    assert_eq!(status, StatusCode::OK);
    let id = Uuid::parse_str(std::str::from_utf8(&body).unwrap()).unwrap();
    assert_eq!(
        find_note(&db.pool, id).await,
        Some(("Child".to_string(), Some(parent)))
    );
    assert_eq!(chunk_contents(&db.pool, id).await, ["Child content"]);
}
