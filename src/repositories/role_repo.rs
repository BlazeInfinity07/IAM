use sqlx::PgPool;
use uuid::Uuid;
use crate::models::roles::Role;

pub async fn insert_role(
    pool: &PgPool,
    name: &str,
    description: Option<&str>,
    organization_id: Uuid,
) -> Result<Role, sqlx::Error> {
    let rec = sqlx::query_as!(
        Role,
        r#"
        INSERT INTO roles (organization_id, name, description)
        VALUES ($1, $2, $3)
        RETURNING id, organization_id, name, description, created_at
        "#,
        organization_id,
        name,
        description
    )
    .fetch_one(pool)
    .await?;

    Ok(rec)
}

pub async fn find_all_roles(
    pool: &PgPool,
    organization_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<Role>, sqlx::Error> {
    sqlx::query_as!(
        Role,
        r#"
        SELECT id, organization_id, name, description, created_at
        FROM roles
        WHERE organization_id = $1
        ORDER BY created_at DESC
        LIMIT $2 OFFSET $3
        "#,
        organization_id,
        limit,
        offset
    )
    .fetch_all(pool)
    .await
}

pub async fn assign_role_to_user(
    pool: &PgPool,
    user_id: Uuid,
    organization_id: Uuid,
    role_id: Uuid,
) -> Result<(), sqlx::Error> {
    let membership_id: Uuid = sqlx::query_scalar!(
        "SELECT id FROM memberships WHERE user_id = $1 AND organization_id = $2",
        user_id,
        organization_id
    )
    .fetch_one(pool)
    .await?;

    sqlx::query!(
        "INSERT INTO member_roles (membership_id, role_id) VALUES ($1, $2)",
        membership_id,
        role_id
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn remove_role_from_user(
    pool: &PgPool,
    user_id: Uuid,
    organization_id: Uuid,
    role_id: Uuid,
) -> Result<(), sqlx::Error> {
    let membership_id: Uuid = sqlx::query_scalar!(
        "SELECT id FROM memberships WHERE user_id = $1 AND organization_id = $2",
        user_id,
        organization_id
    )
    .fetch_one(pool)
    .await?;

    sqlx::query!(
        "DELETE FROM member_roles WHERE membership_id = $1 AND role_id = $2",
        membership_id,
        role_id
    )
    .execute(pool)
    .await?;

    Ok(())
}