//! Integration tests for `POST /notes/import`. Requires a running Docker daemon.

use std::io::{Cursor, Write};

use axum::{
    body::Body,
    http::{Request, StatusCode, header::CONTENT_TYPE},
};
use uuid::Uuid;
use zip::{ZipWriter, write::FileOptions};

use crate::test_support::{app, chunk_contents, send, setup_db};

fn upload_request(file: &[u8]) -> Request<Body> {
    let mut body = b"--boundary\r\n\
        Content-Disposition: form-data; name=\"file\"; filename=\"notes.zip\"\r\n\
        Content-Type: application/zip\r\n\r\n"
        .to_vec();
    body.extend_from_slice(file);
    body.extend_from_slice(b"\r\n--boundary--\r\n");

    Request::post("/notes/import")
        .header(CONTENT_TYPE, "multipart/form-data; boundary=boundary")
        .body(Body::from(body))
        .unwrap()
}

#[tokio::test]
async fn imports_each_zip_entry_as_a_note() {
    let db = setup_db().await;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.add_directory("work", FileOptions::default()).unwrap();
    zip.start_file("work/todo.md", FileOptions::default())
        .unwrap();
    zip.write_all(b"Write more tests").unwrap();
    let archive = zip.finish().unwrap().into_inner();

    let (status, _) = send(app(&db.pool), upload_request(&archive)).await;

    assert_eq!(status, StatusCode::ACCEPTED);
    let notes: Vec<(Uuid, String)> = sqlx::query_as("SELECT id, title FROM notes ORDER BY title")
        .fetch_all(&db.pool)
        .await
        .unwrap();
    let titles: Vec<&str> = notes.iter().map(|(_, title)| title.as_str()).collect();
    assert_eq!(titles, ["work/", "work/todo.md"]);
    assert!(chunk_contents(&db.pool, notes[0].0).await.is_empty());
    assert_eq!(
        chunk_contents(&db.pool, notes[1].0).await,
        ["Write more tests"]
    );
}

#[tokio::test]
async fn returns_400_for_invalid_zip() {
    let db = setup_db().await;

    let (status, _) = send(app(&db.pool), upload_request(b"not a zip")).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
}
