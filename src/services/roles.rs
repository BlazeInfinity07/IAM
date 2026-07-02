use sqlx::PgPool;
use uuid::Uuid;
use crate::models::roles::Role;
use crate::repositories::role_repo;

#[derive(Debug)]
pub enum RoleServiceError {
    Conflict(String),
    NotFound(String),
    Database(sqlx::Error),
}

pub async fn create_role(
    pool: &PgPool,
    name: &str,
    description: Option<&str>,
    organization_id: Uuid,
) -> Result<Role, RoleServiceError> {
    role_repo::insert_role(pool, name, description, organization_id)
        .await
        .map_err(RoleServiceError::Database)
}

pub async fn list_roles(
    pool: &PgPool,
    organization_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<Role>, RoleServiceError> {
    role_repo::find_all_roles(pool, organization_id, limit, offset)
        .await
        .map_err(RoleServiceError::Database)
}

pub async fn assign_role(
    pool: &PgPool,
    user_id: Uuid,
    organization_id: Uuid,
    role_id: Uuid,
) -> Result<(), RoleServiceError> {
    role_repo::assign_role_to_user(pool, user_id, organization_id, role_id)
        .await
        .map_err(RoleServiceError::Database)
}

pub async fn remove_role(
    pool: &PgPool,
    user_id: Uuid,
    organization_id: Uuid,
    role_id: Uuid,
) -> Result<(), RoleServiceError> {
    role_repo::remove_role_from_user(pool, user_id, organization_id, role_id)
        .await
        .map_err(RoleServiceError::Database)
}