use axum::{Router, routing::{get, post, patch, delete}};
use crate::handlers::user::{get_me, patch_me};
use crate::config::AppState;
use crate::handlers::organizations::{
    create_organization_with_auth,
    get_organization_with_auth,
    list_organizations_for_user,
};
use crate::handlers::permission::{
    list_permissions,
    assign_permission,
    remove_permission,
};
use crate::handlers::roles::{
    create_role,
    list_roles,
    assign_role_to_user,
    remove_role_from_user,
};
use crate::handlers::sessions::{list_sessions, revoke_session};
use crate::handlers::api_keys::{
    create_api_key_handler,
    list_api_keys_handler,
    delete_api_key_handler,
};
use crate::handlers::audit_logs::list_audit_logs_handler;
use crate::handlers::membership::list_members;

pub fn create_routes(_pool: sqlx::PgPool) -> Router<AppState> {
    Router::new()
        // Health + root
        .route("/", get(|| async { "Welcome to IAM Platform" }))
        .route("/health", get(|| async { "OK" }))

        // Auth endpoints
        .route("/auth/register", post(crate::handlers::auth::register))
        .route("/auth/login", post(crate::handlers::auth::login))
        .route("/auth/refresh", post(crate::handlers::auth::refresh))
        .route("/auth/logout", post(crate::handlers::auth::logout))

        // User endpoints (protected)
        .route("/users/me", get(get_me))
        .route("/users/me", patch(patch_me))

        // Organization endpoints (protected, auth checked inside handler)
        .route("/organizations", post(create_organization_with_auth))
        .route("/organizations/:id", get(get_organization_with_auth))
        .route("/users/:user_id/organizations", get(list_organizations_for_user))

        // Role endpoints (scoped to an organization)
        .route("/roles", post(create_role))
        .route("/organizations/:organization_id/roles", get(list_roles))
        .route(
            "/organizations/:organization_id/users/:user_id/roles/:role_id",
            post(assign_role_to_user),
        )
        .route(
            "/organizations/:organization_id/users/:user_id/roles/:role_id",
            delete(remove_role_from_user),
        )

        // Permission endpoints (admin-only, auth checked inside handler)
        .route("/permissions", get(list_permissions))
        .route("/roles/:id/permissions/:permission_id", post(assign_permission))
        .route("/roles/:id/permissions/:permission_id", delete(remove_permission))

        // Session endpoints (protected, auth checked inside handler)
        .route("/sessions", get(list_sessions)) // list with pagination
        .route("/sessions/:id", delete(revoke_session)) // revoke by ID

        // API key endpoints
        .route("/api-keys", post(create_api_key_handler)) // create
        .route("/api-keys/list", get(list_api_keys_handler)) // list
        .route("/api-keys/:id", delete(delete_api_key_handler)) // delete
        
        // Audit log endpoints
        .route("/audit-logs", get(list_audit_logs_handler))
        
        // Membership endpoints
        .route("/organizations/:organization_id/members", get(list_members))
}
