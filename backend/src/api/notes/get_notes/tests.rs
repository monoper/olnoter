//! Integration tests for `GET /notes`. Requires a running Docker daemon.
//! Run with: `cargo test get_notes`

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    routing::get,
};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use super::{NoteListEntry, get_notes};
use crate::test_support::setup_db;

async fn insert_note(pool: &PgPool, id: u128, parent: Option<u128>) -> Uuid {
    // Fixed ids keep the sort order obvious and deterministic.
    let id = Uuid::from_u128(id);
    sqlx::query("INSERT INTO notes (id, title, parent_note_id) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(format!("note {id}"))
        .bind(parent.map(Uuid::from_u128))
        .execute(pool)
        .await
        .unwrap();
    id
}

async fn fetch_page(pool: &PgPool, uri: &str) -> Vec<NoteListEntry> {
    let app = Router::new()
        .route("/notes", get(get_notes))
        .with_state(pool.clone());
    let response = app
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

fn ids(notes: &[NoteListEntry]) -> Vec<Uuid> {
    notes.iter().map(|n| n.id).collect()
}

#[tokio::test]
async fn paginates_roots_and_keeps_their_full_subtrees() {
    let db = setup_db().await;
    let root_1 = insert_note(&db.pool, 1, None).await;
    let root_2 = insert_note(&db.pool, 2, None).await;
    let root_3 = insert_note(&db.pool, 3, None).await;
    // Descendants must not count towards the limit.
    let child = insert_note(&db.pool, 10, Some(1)).await;
    let grandchild = insert_note(&db.pool, 11, Some(10)).await;
    let last_child = insert_note(&db.pool, 12, Some(3)).await;

    let page_1 = fetch_page(&db.pool, "/notes?limit=2").await;
    assert_eq!(ids(&page_1), [root_1, root_2]);
    assert_eq!(ids(&page_1[0].child_notes), [child]);
    assert_eq!(ids(&page_1[0].child_notes[0].child_notes), [grandchild]);
    assert!(page_1[1].child_notes.is_empty());

    // The cursor is the last *root* id, not the last nested id.
    let page_2 = fetch_page(&db.pool, &format!("/notes?limit=2&last_id={root_2}")).await;
    assert_eq!(ids(&page_2), [root_3]);
    assert_eq!(ids(&page_2[0].child_notes), [last_child]);

    let page_3 = fetch_page(&db.pool, &format!("/notes?limit=2&last_id={root_3}")).await;
    assert!(page_3.is_empty());
}
