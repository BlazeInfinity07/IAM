use axum::{extract::{Path, State, Query}, Json};
use axum::http::StatusCode;
use uuid::Uuid;
use crate::middleware::auth::CurrentUser;
use crate::services::auth::has_permission;
use crate::config::AppState;
use crate::services::organization_service;
use crate::models::organizations::{Organization, CreateOrgPayload};
use crate::models::pagination::PaginationParams;

/// GET /organizations/:id (with permission check)
pub async fn get_organization_with_auth(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    current_user: CurrentUser,
) -> Result<Json<Organization>, StatusCode> {
    let user_id = Uuid::parse_str(&current_user.user_id).unwrap();

    let allowed = has_permission(&state.db, user_id, id, "organization:read")
        .await
        .unwrap_or(false);

    if !allowed {
        return Err(StatusCode::FORBIDDEN);
    }

    match organization_service::get_organization_by_id(&state.db, id).await {
        Ok(org) => Ok(Json(org)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// POST /organizations (with permission check)
pub async fn create_organization_with_auth(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Json(payload): Json<CreateOrgPayload>,
) -> Result<Json<Organization>, StatusCode> {
    let user_id = Uuid::parse_str(&current_user.user_id).unwrap();

    let allowed = has_permission(&state.db, user_id, Uuid::nil(), "organization:create")
        .await
        .unwrap_or(false);

    if !allowed {
        return Err(StatusCode::FORBIDDEN);
    }

    match organization_service::create_organization(&state.db, user_id, &payload.name, &payload.slug).await {
        Ok(org) => Ok(Json(org)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// GET /users/:user_id/organizations
pub async fn list_organizations_for_user(
    State(state): State<AppState>,
    Path(_requested_user_id): Path<Uuid>,
    current_user: CurrentUser,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<Vec<Organization>>, StatusCode> {
    let user_id = Uuid::parse_str(&current_user.user_id).unwrap();
    let (limit, offset) = pagination.resolve();

    match organization_service::list_organizations_for_user(&state.db, user_id, limit, offset).await {
        Ok(orgs) => Ok(Json(orgs)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}