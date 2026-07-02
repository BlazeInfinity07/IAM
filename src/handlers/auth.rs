use axum::{extract::State, Json, http::HeaderMap};
use serde::Deserialize;
use serde_json::json;
use chrono::{Utc, Duration};
use validator::Validate;

use crate::services::auth::{hash_password, verify_password, generate_jwt, hash_refresh_token};
use crate::repositories::{user, session_repo};
use crate::config::AppState;
use crate::errors::app_error::AppError; // centralized error type

#[derive(Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8))]
    pub password: String,
}

#[derive(Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,
    #[validate(length(min = 8))]
    pub password: String,
}

#[derive(Deserialize, Validate)]
pub struct RefreshRequest {
    #[validate(length(min = 1))]
    pub refresh_token: String,
}

#[derive(Deserialize, Validate)]
pub struct LogoutRequest {
    #[validate(length(min = 1))]
    pub refresh_token: String,
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    let hashed = hash_password(&payload.password);
    user::insert_user(&state.db, &payload.email, &hashed)
        .await
        .map_err(|_| AppError::Internal)?;

    Ok(Json(json!({ "message": "User registered successfully" })))
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    let user = user::find_by_email(&state.db, &payload.email)
        .await
        .map_err(|_| AppError::Unauthorized)?;

    if !verify_password(&payload.password, &user.password_hash) {
        return Err(AppError::Unauthorized);
    }

    let access_token = generate_jwt(&user.id.to_string(), &state.jwt_secret);

    let refresh_token = uuid::Uuid::new_v4().to_string();
    let refresh_token_hash = hash_refresh_token(&refresh_token).map_err(|_| AppError::Internal)?;

    let device_info = headers.get("User-Agent").map(|h| h.to_str().unwrap_or("").to_string());
    let ip_address = headers.get("X-Forwarded-For").map(|h| h.to_str().unwrap_or("").to_string());
    let refresh_expiry = Utc::now() + Duration::days(7);

    session_repo::create(&state.db, user.id, refresh_token_hash, device_info, ip_address, refresh_expiry)
        .await
        .map_err(|_| AppError::Internal)?;

    Ok(Json(json!({
        "access_token": access_token,
        "refresh_token": refresh_token
    })))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(payload): Json<RefreshRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    let session = session_repo::find_by_token(&state.db, &payload.refresh_token)
        .await
        .map_err(|_| AppError::Unauthorized)?;

    session_repo::revoke(&state.db, &session.id).await.map_err(|_| AppError::Internal)?;

    let new_refresh_token = uuid::Uuid::new_v4().to_string();
    let new_refresh_hash = hash_refresh_token(&new_refresh_token).map_err(|_| AppError::Internal)?;
    let refresh_expiry = Utc::now() + Duration::days(7);

    session_repo::create(&state.db, session.user_id, new_refresh_hash, None, None, refresh_expiry)
        .await
        .map_err(|_| AppError::Internal)?;

    let access_token = generate_jwt(&session.user_id.to_string(), &state.jwt_secret);

    Ok(Json(json!({
        "access_token": access_token,
        "refresh_token": new_refresh_token
    })))
}

pub async fn logout(
    State(state): State<AppState>,
    Json(payload): Json<LogoutRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    payload.validate().map_err(|e| AppError::Validation(e.to_string()))?;

    session_repo::revoke_by_token(&state.db, &payload.refresh_token)
        .await
        .map_err(|_| AppError::Unauthorized)?;

    Ok(Json(json!({ "message": "Logged out successfully" })))
}
