//! Integration tests for `DELETE /notes/{id}`. Requires a running Docker daemon.

use axum::http::StatusCode;
use uuid::Uuid;

use crate::test_support::{
    app, chunk_contents, empty_request, find_note, insert_note, send, setup_db,
};

#[tokio::test]
async fn deletes_note_with_its_chunks_and_children() {
    let db = setup_db().await;
    let note = insert_note(&db.pool, "Parent", None, &["content"]).await;
    let child = insert_note(&db.pool, "Child", Some(note), &["child content"]).await;
    let other = insert_note(&db.pool, "Other", None, &["other content"]).await;

    let request = empty_request("DELETE", &format!("/notes/{note}"));
    let (status, _) = send(app(&db.pool), request).await;

    assert_eq!(status, StatusCode::ACCEPTED);
    for deleted in [note, child] {
        assert_eq!(find_note(&db.pool, deleted).await, None);
        assert!(chunk_contents(&db.pool, deleted).await.is_empty());
    }
    assert!(find_note(&db.pool, other).await.is_some());
    assert_eq!(chunk_contents(&db.pool, other).await, ["other content"]);
}

#[tokio::test]
async fn returns_404_for_unknown_note() {
    let db = setup_db().await;

    let request = empty_request("DELETE", &format!("/notes/{}", Uuid::now_v7()));
    let (status, _) = send(app(&db.pool), request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}
