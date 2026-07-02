use axum::{
    extract::{State, Json},
    response::IntoResponse,
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::config::AppState;
use crate::middleware::auth::CurrentUser;
use crate::repositories::user::{find_user_by_id, update_user_profile};

#[derive(Deserialize)]
pub struct UpdateProfile {
    pub email: Option<String>,
    pub password_hash: Option<String>,
}

pub async fn get_me(
    State(state): State<AppState>,
    CurrentUser { user_id }: CurrentUser, // user_id: String, from JWT
) -> impl IntoResponse {
    match Uuid::parse_str(&user_id) {
        Ok(parsed_id) => {
            match find_user_by_id(&state.db, parsed_id).await {
                Ok(user) => Json(json!({
                    "id": user.id,
                    "email": user.email,
                })),
                Err(_) => Json(json!({ "error": "User not found" })),
            }
        }
        Err(_) => Json(json!({ "error": "Invalid user ID" })),
    }
}
pub async fn patch_me(
    State(state): State<AppState>,
    CurrentUser { user_id }: CurrentUser,
    Json(payload): Json<UpdateProfile>,
) -> impl IntoResponse {
    // Parse UUID from JWT claim
    let parsed_id = match Uuid::parse_str(&user_id) {
        Ok(id) => id,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({ "error": "Invalid UUID" }))),
    };

    // Check if user exists
    match find_user_by_id(&state.db, parsed_id).await {
        Ok(_) => {
            // Update profile
            match update_user_profile(&state.db, parsed_id, payload.email, payload.password_hash).await {
                Ok(user) => (StatusCode::OK, Json(json!({
                    "id": user.id,
                    "email": user.email,
                }))),
                Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "Update failed" }))),
            }
        }
        Err(_) => (StatusCode::FORBIDDEN, Json(json!({ "error": "Not authorized to update this user" }))),
    }
}
