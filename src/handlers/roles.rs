use axum::{extract::{Path, State}, Json};
use uuid::Uuid;
use crate::config::AppState;
use crate::models::roles::Role;
use crate::services::roles;
use crate::middleware::auth::CurrentUser;
use crate::services::auth::has_permission;
use axum::http::StatusCode;
use axum::extract::Query;
use crate::models::pagination::PaginationParams;

#[derive(serde::Deserialize)]
pub struct CreateRolePayload {
    pub name: String,
    pub description: Option<String>,
    pub organization_id: Uuid,
}

/// POST /roles
pub async fn create_role(
    State(state): State<AppState>,
    current_user: CurrentUser,
    Json(payload): Json<CreateRolePayload>,
) -> Result<Json<Role>, StatusCode> {
    let user_id = Uuid::parse_str(&current_user.user_id).unwrap();

    let allowed = has_permission(&state.db, user_id, payload.organization_id, "role:create")
        .await
        .unwrap_or(false);

    if !allowed {
        return Err(StatusCode::FORBIDDEN);
    }

    match roles::create_role(
        &state.db,
        &payload.name,
        payload.description.as_deref(),
        payload.organization_id,
    )
    .await {
        Ok(role) => Ok(Json(role)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// GET /organizations/:organization_id/roles
pub async fn list_roles(
    State(state): State<AppState>,
    Path(organization_id): Path<Uuid>,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<Vec<Role>>, StatusCode> {
    let (limit, offset) = pagination.resolve();

    match roles::list_roles(&state.db, organization_id, limit, offset).await {
        Ok(roles) => Ok(Json(roles)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// POST /organizations/:organization_id/users/:user_id/roles/:role_id
pub async fn assign_role_to_user(
    State(state): State<AppState>,
    Path((organization_id, user_id, role_id)): Path<(Uuid, Uuid, Uuid)>,
    current_user: CurrentUser,
) -> Result<StatusCode, StatusCode> {
    let caller_id = Uuid::parse_str(&current_user.user_id).unwrap();

    let allowed = has_permission(&state.db, caller_id, organization_id, "role:assign")
        .await
        .unwrap_or(false);

    if !allowed {
        return Err(StatusCode::FORBIDDEN);
    }

    match roles::assign_role(&state.db, user_id, organization_id, role_id).await {
        Ok(_) => Ok(StatusCode::CREATED),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// DELETE /organizations/:organization_id/users/:user_id/roles/:role_id
pub async fn remove_role_from_user(
    State(state): State<AppState>,
    Path((organization_id, user_id, role_id)): Path<(Uuid, Uuid, Uuid)>,
    current_user: CurrentUser,
) -> Result<StatusCode, StatusCode> {
    let caller_id = Uuid::parse_str(&current_user.user_id).unwrap();

    let allowed = has_permission(&state.db, caller_id, organization_id, "role:remove")
        .await
        .unwrap_or(false);

    if !allowed {
        return Err(StatusCode::FORBIDDEN);
    }

    match roles::remove_role(&state.db, user_id, organization_id, role_id).await {
        Ok(_) => Ok(StatusCode::NO_CONTENT),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
