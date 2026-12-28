//! Shared setup for integration tests. Requires a running Docker daemon.

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header::CONTENT_TYPE},
};
use ollama_rs::Ollama;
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

use crate::{AppState, api::note_routes};

const IMAGE_NAME: &str = "olnoter-postgres";
const IMAGE_TAG: &str = "test";

/// Holds the container alongside the pool: dropping `TestDb` stops the container,
/// so it must outlive every query in the test.
pub struct TestDb {
    _container: ContainerAsync<Postgres>,
    pub pool: PgPool,
}

pub async fn setup_db() -> TestDb {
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

/// The real note routes, for endpoints that don't call Ollama.
pub fn app(pool: &PgPool) -> Router {
    // Nothing listens on port 1, so an unexpected Ollama call fails straight away.
    app_with_ollama(pool, "http://127.0.0.1:1")
}

/// The real note routes, with Ollama requests sent to `ollama_url`.
pub fn app_with_ollama(pool: &PgPool, ollama_url: &str) -> Router {
    let (router, _) = note_routes().split_for_parts();
    router.with_state(AppState {
        db_pool: pool.clone(),
        ollama: Ollama::builder().url(ollama_url).build(),
    })
}

pub async fn send(app: Router, request: Request<Body>) -> (StatusCode, Vec<u8>) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, body.to_vec())
}

pub fn empty_request(method: &str, uri: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

pub fn json_request(method: &str, uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

/// Inserts a note directly, with one chunk per entry in `chunks`.
pub async fn insert_note(
    pool: &PgPool,
    title: &str,
    parent: Option<Uuid>,
    chunks: &[&str],
) -> Uuid {
    let note_id = Uuid::now_v7();
    sqlx::query("INSERT INTO notes (id, title, parent_note_id) VALUES ($1, $2, $3)")
        .bind(note_id)
        .bind(title)
        .bind(parent)
        .execute(pool)
        .await
        .unwrap();

    for (index, content) in chunks.iter().enumerate() {
        sqlx::query(
            "INSERT INTO note_chunks (id, note_id, chunk_index, content, content_hash)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(Uuid::now_v7())
        .bind(note_id)
        .bind(index as i32)
        .bind(content)
        .bind(sha256::digest(*content))
        .execute(pool)
        .await
        .unwrap();
    }

    note_id
}

/// Returns `(title, parent_note_id)`, or `None` if the note doesn't exist.
pub async fn find_note(pool: &PgPool, id: Uuid) -> Option<(String, Option<Uuid>)> {
    sqlx::query_as("SELECT title, parent_note_id FROM notes WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .unwrap()
}

/// Returns the content of a note's chunks, in order.
pub async fn chunk_contents(pool: &PgPool, note_id: Uuid) -> Vec<String> {
    sqlx::query_scalar("SELECT content FROM note_chunks WHERE note_id = $1 ORDER BY chunk_index")
        .bind(note_id)
        .fetch_all(pool)
        .await
        .unwrap()
}
