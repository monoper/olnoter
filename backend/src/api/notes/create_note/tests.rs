//! Integration tests for `POST /notes`. Requires a running Docker daemon.

use axum::http::StatusCode;
use serde_json::json;
use uuid::Uuid;

use crate::test_support::{app, chunk_contents, find_note, json_request, send, setup_db};

#[tokio::test]
async fn creates_root_note_with_content() {
    let db = setup_db().await;
    let input = json!({ "title": "Groceries", "content": "Milk and eggs" });

    let (status, body) = send(app(&db.pool), json_request("POST", "/notes", input)).await;

    assert_eq!(status, StatusCode::OK);
    let id = Uuid::parse_str(std::str::from_utf8(&body).unwrap()).unwrap();
    assert_eq!(
        find_note(&db.pool, id).await,
        Some(("Groceries".to_string(), None))
    );
    assert_eq!(chunk_contents(&db.pool, id).await, ["Milk and eggs"]);
}

#[tokio::test]
async fn rejects_missing_content() {
    let db = setup_db().await;
    let input = json!({ "title": "Groceries" });

    let (status, _) = send(app(&db.pool), json_request("POST", "/notes", input)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
