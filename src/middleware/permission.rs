use axum::{
    http::StatusCode,
    middleware::Next,
    response::Response,
    extract::Request,
};
use sqlx::PgPool;
use uuid::Uuid;
use crate::middleware::auth::CurrentUser;
use crate::services::auth::has_permission;

/// Middleware to enforce permissions on routes
pub async fn require_permission(
    req: Request,
    next: Next,
    pool: PgPool,
    org_id: Uuid,
    permission: &'static str,
) -> Result<Response, StatusCode> {
    // Extract CurrentUser from request (already validated JWT)
    let user = req.extensions().get::<CurrentUser>()
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Check if user has the required permission
    match has_permission(&pool, Uuid::parse_str(&user.user_id).unwrap(), org_id, permission).await {
        Ok(true) => Ok(next.run(req).await),
        Ok(false) => Err(StatusCode::FORBIDDEN),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
