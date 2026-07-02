use sqlx::{PgPool, Result};
use uuid::Uuid;
use crate::models::permission::Permission;

pub struct PermissionRepository<'a> {
    pub pool: &'a PgPool,
}

impl<'a> PermissionRepository<'a> {
    // Get all permissions (global catalog)
    pub async fn list_permissions(&self) -> Result<Vec<Permission>> {
        sqlx::query_as::<_, Permission>("SELECT * FROM permissions")
            .fetch_all(self.pool)
            .await
    }

    // Assign a permission to a role
    pub async fn assign_permission(&self, role_id: Uuid, permission_id: Uuid) -> Result<u64> {
        sqlx::query(
            "INSERT INTO role_permissions (role_id, permission_id) VALUES ($1, $2)
             ON CONFLICT DO NOTHING"
        )
        .bind(role_id)
        .bind(permission_id)
        .execute(self.pool)
        .await
        .map(|res| res.rows_affected())
    }

    // Remove a permission from a role
    pub async fn remove_permission(&self, role_id: Uuid, permission_id: Uuid) -> Result<u64> {
        sqlx::query("DELETE FROM role_permissions WHERE role_id = $1 AND permission_id = $2")
            .bind(role_id)
            .bind(permission_id)
            .execute(self.pool)
            .await
            .map(|res| res.rows_affected())
    }
}
