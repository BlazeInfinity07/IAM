use sqlx::PgPool;
use uuid::Uuid;
use crate::models::membership::MemberWithEmail;

pub async fn list_members_for_organization(
    pool: &PgPool,
    organization_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<MemberWithEmail>, sqlx::Error> {
    sqlx::query_as::<_, MemberWithEmail>(
        r#"
        SELECT m.id, m.user_id, u.email, m.organization_id, m.role, m.created_at
        FROM memberships m
        INNER JOIN users u ON u.id = m.user_id
        WHERE m.organization_id = $1
        ORDER BY m.created_at DESC
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(organization_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await
}