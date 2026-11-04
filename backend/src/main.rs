use axum::extract::FromRef;
use axum::http::{HeaderValue, Method};
use axum::routing::{get, post, put};
use axum::{
    Router,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use ollama_rs::Ollama;
use ollama_rs::error::OllamaError;
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::io::Error;
use thiserror::Error;
use tokio::{net::TcpListener, time::Duration};
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::AppError::IncomingUpdateError;
use crate::api::create_note::__path_create_note;
use crate::api::create_note::create_note;
use crate::api::get_note::__path_get_note;
use crate::api::get_note::get_note;
use crate::api::get_notes::__path_get_notes;
use crate::api::get_notes::get_notes;
use crate::api::search_notes::__path_search_notes;
use crate::api::search_notes::search_notes;
use crate::api::update_note::__path_update_note;
use crate::api::update_note::update_note;
use crate::background_worker::embedding_worker;
mod api;
mod background_worker;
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
#[openapi(paths(get_note, create_note, get_notes, search_notes, update_note))]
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

    //Needs to be updated to handle failure
    let _ = sqlx::migrate!("./migrations").run(&pool).await;

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/notes/{id}", get(get_note))
        .route("/notes/{id}", put(update_note))
        .route("/notes", get(get_notes))
        .route("/notes", post(create_note))
        .route("/notes/search", get(search_notes))
        .with_state(app_state)
        .layer(cors);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::debug!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, _message) = match self {
            AppError::DbError(msg) => (StatusCode::NOT_FOUND, msg),
            IncomingUpdateError(_error) => todo!(),
            AppError::ParsingFailed => todo!(),
            AppError::OllamaEmbeddingGenerationError(_error) => todo!(),
        };
        (status, "".to_string()).into_response()
    }
}

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Error with DB")]
    DbError(#[from] sqlx::Error),
    #[error("Incoming note failed to deserialize!")]
    IncomingUpdateError(#[from] serde_json::Error),
    #[error("Failed to parse message text into String!")]
    ParsingFailed,
    #[error("Failed to process content into embedding")]
    OllamaEmbeddingGenerationError(#[from] OllamaError),
}

#[cfg(test)]
mod tests {}
