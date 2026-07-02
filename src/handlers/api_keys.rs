use axum::{extract::{State, Path}, Json, http::StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::services::api_keys::{list_api_keys, delete_api_key, create_api_key};
use crate::config::AppState;
use crate::models::api_keys::ApiKey;
use crate::middleware::auth::CurrentUser;

#[derive(Deserialize)]
pub struct ListApiKeysRequest {
    pub organization_id: Uuid,
}

#[derive(Deserialize)]
pub struct CreateApiKeyRequest {
    pub organization_id: Uuid,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Serialize)]
pub struct CreateApiKeyResponse {
    pub id: Uuid,
    pub name: String,
    pub prefix: String,
    pub raw_key: String, // shown ONCE — client must save it now
}

pub async fn create_api_key_handler(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Json(payload): Json<CreateApiKeyRequest>,
) -> Result<Json<CreateApiKeyResponse>, (StatusCode, String)> {
    let actor_id = Uuid::parse_str(&current_user.user_id).ok();

    match create_api_key(
        &state.db,
        payload.organization_id,
        actor_id,
        &payload.name,
        payload.description.as_deref(),
    ).await {
        Ok((key, raw_key)) => Ok(Json(CreateApiKeyResponse {
            id: key.id,
            name: key.name,
            prefix: key.prefix,
            raw_key,
        })),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

pub async fn list_api_keys_handler(
    State(state): State<AppState>,
    Json(payload): Json<ListApiKeysRequest>,
) -> Result<Json<Vec<ApiKey>>, (StatusCode, String)> {
    match list_api_keys(&state.db, payload.organization_id).await {
        Ok(keys) => Ok(Json(keys)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

#[derive(Deserialize)]
pub struct DeleteApiKeyQuery {
    pub organization_id: Uuid,
}

pub async fn delete_api_key_handler(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Path(key_id): Path<Uuid>,
    Json(payload): Json<DeleteApiKeyQuery>,
) -> Result<StatusCode, (StatusCode, String)> {
    let actor_id = Uuid::parse_str(&current_user.user_id).ok();

    match delete_api_key(&state.db, payload.organization_id, actor_id, key_id).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}