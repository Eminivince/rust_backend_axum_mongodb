use futures::stream::{StreamExt, TryStreamExt};
use std::{os::macos::raw::stat, sync::Arc};

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use bson::{DateTime as BsonDateTime, doc, oid::ObjectId};

use crate::{
    models::note::{self, Note},
    state::AppState,
};

pub async fn create_note(
    State(state): State<Arc<AppState>>,
    Json(mut payload): Json<Note>,
) -> Response {
    //Get the user making request
    let user_id = payload.user_id.clone();

    match state.users.find_one(doc! {"user_id": user_id}).await {
        Ok(Some(_user)) => println!("user found"),
        Ok(None) => return (StatusCode::BAD_REQUEST, format!("user not found")).into_response(),
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to fetch user: {}", e),
            )
                .into_response();
        }
    }

    payload.id = Some(ObjectId::new());
    let now = BsonDateTime::now();
    payload.created_at = Some(now);
    payload.updated_at = Some(now);

    match state.notes.insert_one(&payload).await {
        Ok(_) => (StatusCode::CREATED, Json(payload)).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST).into_response(),
    }
}

pub async fn get_notes(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<Note>,
) -> Response {
    let id = payload.user_id;

    match state.notes.find(doc! {"user_id": id}).await {
        Ok(note) => {
            let notes: Vec<Note> = note.try_collect().await.unwrap_or_default();
            Json(notes).into_response()
        }
        Err(_e) => (StatusCode::NOT_FOUND).into_response(),
    }
}
