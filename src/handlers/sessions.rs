use axum::{
    extract::{State, Path, Query},
    Json,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    config::AppState,
    repositories::session_repo,
    middleware::auth::CurrentUser,
    errors::app_error::AppError,
};

#[derive(Deserialize)]
pub struct SessionQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// GET /sessions → paginated list
pub async fn list_sessions(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Query(params): Query<SessionQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    // Parse user_id safely
    let user_id = Uuid::parse_str(&current_user.user_id)
        .map_err(|_| AppError::Validation("Invalid user_id format".into()))?;

    // Defaults
    let limit = params.limit.unwrap_or(10);
    let offset = params.offset.unwrap_or(0);

    // Repository calls
    let sessions = session_repo::find_sessions_paginated(&state.db, user_id, limit, offset).await?;
    let total = session_repo::count_sessions_by_user(&state.db, user_id).await?;

    // Structured JSON response
    Ok(Json(json!({
        "total": total,
        "limit": limit,
        "offset": offset,
        "sessions": sessions
    })))
}

/// DELETE /sessions/:id → revoke session
pub async fn revoke_session(
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
    current_user: CurrentUser,
) -> Result<Json<serde_json::Value>, AppError> {
    // Parse user_id safely
    let user_id = Uuid::parse_str(&current_user.user_id)
        .map_err(|_| AppError::Validation("Invalid user_id format".into()))?;

    // Ensure session exists
    let session = session_repo::find_by_id(&state.db, &session_id)
        .await
        .map_err(|_| AppError::NotFound)?;

    // Ownership check
    if session.user_id != user_id {
        return Err(AppError::Unauthorized);
    }

    // Revoke session
    session_repo::revoke(&state.db, &session_id)
        .await
        .map_err(|_| AppError::Internal)?;

    // Success response
    Ok(Json(json!({ "message": "Session revoked successfully" })))
}
