use axum::{extract::{State, Query}, Json};
use serde::Deserialize;
use uuid::Uuid;
use crate::services::audit_logs::list_audit_logs;
use crate::AppState;
use crate::models::audit_logs::AuditLog;

#[derive(Deserialize)]
pub struct ListAuditLogsQuery {
    pub organization_id: Uuid,
}

pub async fn list_audit_logs_handler(
    State(state): State<AppState>,
    Query(params): Query<ListAuditLogsQuery>,
) -> Result<Json<Vec<AuditLog>>, (axum::http::StatusCode, String)> {
    match list_audit_logs(&state.db, params.organization_id).await {
        Ok(logs) => Ok(Json(logs)),
        Err(e) => Err((axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}
