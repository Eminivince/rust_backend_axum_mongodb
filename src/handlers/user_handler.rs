use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use std::sync::Arc;
extern crate bcrypt;
use bcrypt::{DEFAULT_COST, hash, verify};
use bson::{DateTime as BsonDateTime, doc, oid::ObjectId};

use crate::{models::user::User, state::AppState};

//handlers
pub async fn sign_up(
    State(state): State<Arc<AppState>>,
    Json(mut payload): Json<User>,
) -> Response {
    payload.user_id = Some(ObjectId::new().to_string());

    let now = BsonDateTime::now();
    payload.created_at = Some(now);
    payload.updated_at = Some(now);

    //hash user password
    let hashed = hash(&payload.password, DEFAULT_COST).unwrap();

    payload.password = hashed;

    match state.users.insert_one(&payload).await {
        Ok(_) => (StatusCode::CREATED, Json(payload)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to create user: {}", e),
        )
            .into_response(),
    }
}

pub async fn sign_in(
    State(state): State<Arc<AppState>>,
    Json(mut payload): Json<User>,
) -> Response {
    //find if user exists
    match state
        .users
        .find_one(doc! {"username": payload.username})
        .await
    {
        Ok(Some(user)) => {
            verify(&payload.password, &user.password).expect("wrong password");

            println!("user found {:?}", &user);

            Json(user).into_response()
        }
        Ok(None) => (StatusCode::BAD_REQUEST, format!("user not found")).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to create user: {}", e),
        )
            .into_response(),
    }
}
