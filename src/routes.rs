use crate::handlers::note_handler::create_note;
use crate::handlers::note_handler::get_notes;
use crate::handlers::user_handler::{sign_in, sign_up};
use crate::state::AppState;
use axum::{
    Router,
    routing::{delete, get, post, put},
};
use std::sync::Arc;

pub fn app_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(|| async { "API health ok!" }))
        .route("/sign_up", post(sign_up))
        .route("/sign_in", get(sign_in))
        .route("/create", post(create_note))
        .route("/get_all_notes", get(get_notes))
        .with_state(state)
}
