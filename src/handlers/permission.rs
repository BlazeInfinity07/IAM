use axum::{extract::Path, Extension, Json};
use sqlx::PgPool;
use uuid::Uuid;
use crate::repositories::permission_repo::PermissionRepository;
use crate::models::permission::Permission;

/// GET /permissions → list all permissions in the catalog
pub async fn list_permissions(
    Extension(pool): Extension<PgPool>,
) -> Json<Vec<Permission>> {
    let repo = PermissionRepository { pool: &pool };
    let permissions = repo
        .list_permissions()
        .await
        .expect("Failed to list permissions");
    Json(permissions)
}

/// POST /roles/:id/permissions/:permission_id → assign a permission to a role
pub async fn assign_permission(
    Extension(pool): Extension<PgPool>,
    Path((role_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Json<String> {
    let repo = PermissionRepository { pool: &pool };
    let rows = repo
        .assign_permission(role_id, permission_id)
        .await
        .expect("Failed to assign permission");
    Json(format!("Assigned {} permission(s)", rows))
}

/// DELETE /roles/:id/permissions/:permission_id → remove a permission from a role
pub async fn remove_permission(
    Extension(pool): Extension<PgPool>,
    Path((role_id, permission_id)): Path<(Uuid, Uuid)>,
) -> Json<String> {
    let repo = PermissionRepository { pool: &pool };
    let rows = repo
        .remove_permission(role_id, permission_id)
        .await
        .expect("Failed to remove permission");
    Json(format!("Removed {} permission(s)", rows))
}
