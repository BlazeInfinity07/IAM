use axum::{extract::{Path, State, Query}, Json, http::StatusCode};
use uuid::Uuid;
use crate::config::AppState;
use crate::middleware::auth::CurrentUser;
use crate::models::membership::MemberWithEmail;
use crate::models::pagination::PaginationParams;
use crate::services::membership;

/// GET /organizations/:organization_id/members
pub async fn list_members(
    State(state): State<AppState>,
    Path(organization_id): Path<Uuid>,
    _current_user: CurrentUser,
    Query(pagination): Query<PaginationParams>,
) -> Result<Json<Vec<MemberWithEmail>>, StatusCode> {
    let (limit, offset) = pagination.resolve();

    match membership::list_members_for_organization(&state.db, organization_id, limit, offset).await {
        Ok(members) => Ok(Json(members)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}