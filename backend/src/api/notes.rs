mod bulk_import_notes;
mod create_child_note;
mod create_note;
mod delete_note;
mod export_note;
mod get_note;
mod get_notes;
mod search_notes;
mod update_note;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;
pub fn note_routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_note::create_note))
        .routes(routes!(get_note::get_note))
        .routes(routes!(get_notes::get_notes))
        .routes(routes!(search_notes::search_notes))
        .routes(routes!(update_note::update_note))
        .routes(routes!(delete_note::delete_note))
        .routes(routes!(bulk_import_notes::bulk_import_notes))
        .routes(routes!(export_note::export_note))
        .routes(routes!(create_child_note::create_child_note))
}
