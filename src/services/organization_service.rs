use sqlx::PgPool;
use uuid::Uuid;
use crate::models::organizations::Organization;
use crate::repositories::organization_repo;

#[derive(Debug)]
pub enum OrgServiceError {
    Conflict(String),   // e.g. duplicate slug
    NotFound(String),   // org not found
    Database(sqlx::Error),
}

impl From<sqlx::Error> for OrgServiceError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => OrgServiceError::NotFound("Organization not found".into()),
            sqlx::Error::Database(db_err) if db_err.code() == Some("23505".into()) => {
                OrgServiceError::Conflict("Duplicate organization slug or name".into())
            }
            _ => OrgServiceError::Database(err),
        }
    }
}

pub async fn create_organization(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    slug: &str,
) -> Result<Organization, OrgServiceError> {
    organization_repo::create_organization(pool, user_id, name, slug)
        .await
        .map_err(Into::into)
}

pub async fn get_organization_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Organization, OrgServiceError> {
    organization_repo::get_organization_by_id(pool, id)
        .await
        .map_err(Into::into)
}

pub async fn list_organizations_for_user(
    pool: &PgPool,
    user_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<Organization>, OrgServiceError> {
    organization_repo::list_organizations_for_user(pool, user_id, limit, offset)
        .await
        .map_err(Into::into)
}