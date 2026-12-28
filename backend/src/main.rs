use axum::Json;
use axum::extract::{FromRef, multipart};
use axum::http::{HeaderValue, Method};
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use ollama_rs::Ollama;
use ollama_rs::error::OllamaError;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::io::Error;
use text_splitter::{ChunkCapacityError, ChunkConfigError};
use thiserror::Error;
use tokio::{net::TcpListener, time::Duration};
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;
use zip::result::ZipError;

use crate::background_worker::embedding_worker;
mod api;
mod background_worker;
#[cfg(test)]
mod test_support;
mod utils;

#[derive(Clone)]
struct AppState {
    db_pool: PgPool,
    ollama: Ollama,
}

impl FromRef<AppState> for PgPool {
    fn from_ref(app_state: &AppState) -> Self {
        app_state.db_pool.clone()
    }
}

#[derive(OpenApi)]
struct ApiDoc;

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cors = CorsLayer::new()
        .allow_origin("http://localhost:5173".parse::<HeaderValue>().unwrap())
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(tower_http::cors::Any);

    let db_connection_str = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:password@localhost".to_string());

    // set up connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&db_connection_str)
        .await
        .expect("can't connect to database");

    let ollama = Ollama::builder()
        .host("http://192.168.86.133")
        .port(11390)
        .build();

    let background_pool = pool.clone();
    tokio::spawn(embedding_worker(background_pool, ollama.clone()));

    let app_state = AppState {
        db_pool: pool.clone(),
        ollama: ollama,
    };

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Migration failed to execute.");

    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(api::note_routes())
        .split_for_parts();

    let app = router
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", api))
        .with_state(app_state)
        .layer(cors);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match &self {
            AppError::DbError(sqlx::Error::RowNotFound) => StatusCode::NOT_FOUND,
            AppError::DbError(sqlx::Error::PoolTimedOut) => StatusCode::SERVICE_UNAVAILABLE,
            AppError::DbError(sqlx::Error::Database(e)) if e.is_unique_violation() => {
                StatusCode::CONFLICT
            }
            AppError::DbError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::OllamaEmbeddingGenerationError(_error) => StatusCode::BAD_GATEWAY,
            AppError::TextSplitterError(chunk_capacity_error) => StatusCode::BAD_REQUEST,
            AppError::TextSplitterConfigError(chunk_config_error) => StatusCode::BAD_REQUEST,
            AppError::TokenizerError(error) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::MultipartError(multipart_error) => StatusCode::BAD_REQUEST,
            AppError::ZipError(zip_error) => StatusCode::BAD_REQUEST,
            AppError::IOError(error) => StatusCode::BAD_REQUEST,
        };

        if status.is_server_error() {
            tracing::error!(error = ?self, "request failed");
        }

        (
            status,
            Json(serde_json::json!({ "error": self.to_string() })),
        )
            .into_response()
    }
}

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Error with DB")]
    DbError(#[from] sqlx::Error),
    #[error("Failed to process content into embedding")]
    OllamaEmbeddingGenerationError(#[from] OllamaError),
    #[error("Failed to process content into chunks")]
    TextSplitterError(#[from] ChunkCapacityError),
    #[error("Chunk configuration error: {0}")]
    TextSplitterConfigError(#[from] ChunkConfigError),
    #[error("Tokenizer error: {0}")]
    TokenizerError(#[from] tokenizers::Error),
    #[error("Multipart error: {0}")]
    MultipartError(#[from] multipart::MultipartError),
    #[error("ZipError error: {0}")]
    ZipError(#[from] ZipError),
    #[error("ZipError error: {0}")]
    IOError(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {}
