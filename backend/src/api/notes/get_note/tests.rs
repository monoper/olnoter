//! Integration tests for `GET /notes/{id}`.
//!
//! Each test starts a throwaway Postgres container built from
//! `.devcontainer/postgres.Dockerfile` (it has pgvector + pg_textsearch, which the
//! migrations need), runs the real migrations, and drives the handler through an
//! axum `Router` so routing, extraction and error mapping are all exercised.
//!
//! Requires a running Docker daemon. Run with: `cargo test get_note`

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    routing::get,
};
use serde_json::Value;
use sqlx::{PgPool, postgres::PgPoolOptions};
use testcontainers_modules::{
    postgres::Postgres,
    testcontainers::{
        ContainerAsync, GenericBuildableImage, ImageExt,
        core::BuildImageOptions,
        runners::{AsyncBuilder, AsyncRunner},
    },
};
use tower::ServiceExt;
use uuid::Uuid;

use super::get_note;

const IMAGE_NAME: &str = "olnoter-postgres";
const IMAGE_TAG: &str = "test";

/// Holds the container alongside the pool: dropping `TestDb` stops the container,
/// so it must outlive every query in the test.
struct TestDb {
    _container: ContainerAsync<Postgres>,
    pool: PgPool,
}

async fn setup_db() -> TestDb {
    // Build the project's Postgres image once; later runs reuse the cached tag.
    // The returned GenericImage is dropped: the Postgres module below gives us
    // the right env vars and readiness check, we only need the image to exist.
    let _ = GenericBuildableImage::new(IMAGE_NAME, IMAGE_TAG)
        .with_dockerfile(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../.devcontainer/postgres.Dockerfile"
        ))
        .build_image_with(BuildImageOptions::new().with_skip_if_exists(true))
        .await
        .expect("failed to build test Postgres image");

    // Reuse the Postgres module's env vars and readiness check, but swap in our image.
    // pg_textsearch must be preloaded or `CREATE EXTENSION pg_textsearch` fails.
    let container = Postgres::default()
        .with_name(IMAGE_NAME)
        .with_tag(IMAGE_TAG)
        .with_cmd([
            "postgres",
            "-c",
            "shared_preload_libraries=pg_textsearch",
            "-c",
            "fsync=off",
        ])
        .start()
        .await
        .expect("failed to start Postgres container");

    let host = container.get_host().await.unwrap();
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let url = format!("postgres://postgres:postgres@{host}:{port}/postgres");

    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .expect("failed to connect to test database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("migrations failed");

    TestDb {
        _container: container,
        pool,
    }
}

fn app(pool: PgPool) -> Router {
    Router::new()
        .route("/notes/{id}", get(get_note))
        .with_state(pool)
}

async fn send_get(app: Router, uri: &str) -> (StatusCode, Vec<u8>) {
    let response = app
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, body.to_vec())
}

async fn insert_note(pool: &PgPool, title: &str, chunks: &[(i32, &str)]) -> Uuid {
    let note_id = Uuid::now_v7();
    sqlx::query!(
        "INSERT INTO notes (id, title) VALUES ($1, $2)",
        note_id,
        title
    )
    .execute(pool)
    .await
    .unwrap();

    for (index, content) in chunks {
        sqlx::query!(
            "INSERT INTO note_chunks (id, note_id, chunk_index, content, content_hash)
             VALUES ($1, $2, $3, $4, $5)",
            Uuid::now_v7(),
            note_id,
            index,
            content,
            sha256::digest(*content)
        )
        .execute(pool)
        .await
        .unwrap();
    }

    note_id
}

#[tokio::test]
async fn returns_note_with_chunks_in_index_order() {
    let db = setup_db().await;
    // Inserted out of order on purpose: the endpoint must sort by chunk_index.
    let note_id = insert_note(
        &db.pool,
        "Shopping list",
        &[(2, "third"), (0, "first"), (1, "second")],
    )
    .await;

    let (status, body) = send_get(app(db.pool.clone()), &format!("/notes/{note_id}")).await;

    assert_eq!(status, StatusCode::OK);
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["id"], note_id.to_string());
    assert_eq!(json["title"], "Shopping list");

    let chunks = json["chunks"].as_array().expect("chunks should be an array");
    let indexes: Vec<i64> = chunks.iter().map(|c| c["index"].as_i64().unwrap()).collect();
    let contents: Vec<&str> = chunks.iter().map(|c| c["content"].as_str().unwrap()).collect();
    assert_eq!(indexes, [0, 1, 2]);
    assert_eq!(contents, ["first", "second", "third"]);
}

#[tokio::test]
async fn returns_empty_chunks_for_note_without_content() {
    let db = setup_db().await;
    let note_id = insert_note(&db.pool, "Empty", &[]).await;

    let (status, body) = send_get(app(db.pool.clone()), &format!("/notes/{note_id}")).await;

    assert_eq!(status, StatusCode::OK);
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["chunks"], Value::Array(vec![]));
}

#[tokio::test]
async fn returns_404_for_unknown_note() {
    let db = setup_db().await;

    let (status, body) =
        send_get(app(db.pool.clone()), &format!("/notes/{}", Uuid::now_v7())).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert!(json["error"].is_string(), "expected a JSON error body, got {json}");
}

#[tokio::test]
async fn returns_400_for_malformed_id() {
    let db = setup_db().await;

    let (status, _) = send_get(app(db.pool.clone()), "/notes/not-a-uuid").await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}
