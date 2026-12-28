//! Integration tests for `PUT /notes/{id}/export`. Requires a running Docker daemon.
//!
//! The endpoint doesn't return the exported file yet, so only the status is checked.

use axum::http::StatusCode;
use uuid::Uuid;

use crate::test_support::{app, empty_request, insert_note, send, setup_db};

#[tokio::test]
async fn accepts_existing_note() {
    let db = setup_db().await;
    let note = insert_note(&db.pool, "Title", None, &["first", "second"]).await;

    let request = empty_request("PUT", &format!("/notes/{note}/export"));
    let (status, _) = send(app(&db.pool), request).await;

    assert_eq!(status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn returns_404_for_unknown_note() {
    let db = setup_db().await;

    let request = empty_request("PUT", &format!("/notes/{}/export", Uuid::now_v7()));
    let (status, _) = send(app(&db.pool), request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}
