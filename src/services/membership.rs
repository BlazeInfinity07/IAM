use sqlx::PgPool;
use uuid::Uuid;
use crate::models::membership::MemberWithEmail;
use crate::repositories::membership;

pub async fn list_members_for_organization(
    pool: &PgPool,
    organization_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<MemberWithEmail>, sqlx::Error> {
    membership::list_members_for_organization(pool, organization_id, limit, offset).await
}